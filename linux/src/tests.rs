use super::*;
use std::{
    io::Read,
    net::{TcpListener, TcpStream},
    process::{Child, Command, Stdio},
    time::{Duration, Instant},
};

fn example() -> Config {
    let mut c = Config::default();
    c.server = "127.0.0.1".into();
    c
}

#[test]
fn rejects_ambiguous_mappings() {
    let mut c = example();
    c.rules.push(Rule {
        name: "EXAMPLE".into(),
        enabled: false,
        ..Rule::default()
    });
    assert!(c.validate().is_err());
    c.rules[1].name = "other".into();
    assert!(c.validate().is_ok());
    c.rules[1].enabled = true;
    assert!(c.validate().is_err());
    c.rules[1].target = "7000".into();
    assert!(c.validate().is_err());
    c.rules.clear();
    assert!(c.validate().is_ok());
}

#[test]
fn safe_config_and_template() {
    let mut c = example();
    for host in [
        "",
        "https://example.com",
        "localhost:80",
        "{{ .Envs.USER }}",
        "bad\naddr",
    ] {
        c.server = host.into();
        assert!(c.validate().is_err());
    }
    c.server = "::1".into();
    c.token = "example-secret".into();
    c.validate().unwrap();
    let settings = toml::to_string(&c).unwrap();
    let template = c.template(&[&c.rules[0]]);
    assert!(!settings.contains(&c.token));
    assert!(!template.contains(&c.token));
    assert!(template.contains("{{ .Envs.FRPTRAY_TOKEN }}"));
    assert!(
        toml::from_str::<Config>(&settings)
            .unwrap()
            .token
            .is_empty()
    );
    assert!(toml::from_str::<toml::Table>(&template).is_ok());
    for port in ["0", "65536", "-1", ""] {
        assert!(config::port(port).is_err());
    }
}

fn listen() -> TcpListener {
    TcpListener::bind(("127.0.0.1", 0)).unwrap()
}
fn number(listener: &TcpListener) -> u16 {
    listener.local_addr().unwrap().port()
}

#[test]
fn stop_cancels_pending_retry() {
    let mut c = example();
    c.rules[0].source = number(&listen()).to_string();
    let session = Session::start(
        std::env::temp_dir().join("frptray-unused"),
        c,
        Waker::new(|| {}),
    );
    loop {
        match session
            .messages
            .recv_timeout(Duration::from_secs(3))
            .unwrap()
        {
            Event::Status(s) if s.contains("15 秒") => break,
            Event::Done(s) => panic!("{s}"),
            _ => {}
        }
    }
    let start = Instant::now();
    drop(session);
    assert!(start.elapsed() < Duration::from_secs(2));
}

struct Server(Child);
impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

#[test]
#[ignore = "requires Linux frps and frpc in PATH"]
fn loopback() {
    let dir = std::env::temp_dir().join(format!("frptray-test-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let (local, server, remote, down, unused) = (listen(), listen(), listen(), listen(), listen());
    let control = number(&server);
    let target = number(&remote);
    let mut c = example();
    c.port = control.to_string();
    c.retry = false;
    c.token = r#"test"secret\value"#.into();
    c.rules[0].source = number(&local).to_string();
    c.rules[0].target = target.to_string();
    c.rules.push(Rule {
        name: "down".into(),
        source: number(&down).to_string(),
        target: number(&unused).to_string(),
        ..Rule::default()
    });
    c.validate().unwrap();
    let file = dir.join("frps.toml");
    fs::write(
        &file,
        format!(
            "bindAddr = '127.0.0.1'\nbindPort = {control}\nauth.token = '{}'\n",
            c.token
        ),
    )
    .unwrap();
    drop((server, remote, down));
    let _server = Server(
        Command::new("frps")
            .arg("-c")
            .arg(file)
            .stdout(Stdio::null())
            .spawn()
            .unwrap(),
    );
    let deadline = Instant::now() + Duration::from_secs(5);
    while TcpStream::connect(("127.0.0.1", control)).is_err() {
        assert!(Instant::now() < deadline);
        std::thread::sleep(Duration::from_millis(30));
    }
    let session = Session::start(dir.clone(), c.clone(), Waker::new(|| {}));
    loop {
        match session
            .messages
            .recv_timeout(Duration::from_secs(6))
            .unwrap()
        {
            Event::Log(line) if line.contains("[example] start proxy success") => break,
            Event::Done(s) => panic!("{s}"),
            Event::Log(line) => eprintln!("{line}"),
            _ => {}
        }
    }
    let template = fs::read_to_string(dir.join("frpc.toml")).unwrap();
    assert!(!template.contains("down"));
    assert!(!template.contains(&c.token));
    let mut client = TcpStream::connect(("127.0.0.1", target)).unwrap();
    client
        .set_read_timeout(Some(Duration::from_secs(4)))
        .unwrap();
    // First connection is the local readiness probe.
    drop(local.accept().unwrap());
    std::thread::spawn(move || local.accept().unwrap().0.write_all(b"hello").unwrap());
    let mut data = [0; 5];
    client.read_exact(&mut data).unwrap();
    assert_eq!(&data, b"hello");
    drop(session);
    let deadline = Instant::now() + Duration::from_secs(3);
    while TcpStream::connect(("127.0.0.1", target)).is_ok() {
        assert!(Instant::now() < deadline);
        std::thread::sleep(Duration::from_millis(30));
    }
    fs::remove_dir_all(dir).unwrap();
}
