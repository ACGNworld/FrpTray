use crate::config::{Config, Rule, atomic, port};
use cpui::Waker;
use std::{
    env,
    io::{self, BufRead, BufReader, Read},
    net::{TcpStream, ToSocketAddrs},
    os::unix::process::CommandExt,
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    sync::mpsc::{self, Receiver, RecvTimeoutError, Sender},
    thread,
    time::Duration,
};

pub fn reachable(r: &Rule) -> bool {
    let Ok(p) = port(&r.source) else { return false };
    (r.local.as_str(), p)
        .to_socket_addrs()
        .is_ok_and(|mut addrs| {
            addrs.any(|a| TcpStream::connect_timeout(&a, Duration::from_millis(1800)).is_ok())
        })
}

pub enum Event {
    Status(String),
    Log(String),
    Done(String),
}

#[derive(Clone)]
struct Output(Sender<Event>, Waker);
impl Output {
    fn post(&self, event: Event) {
        if self.0.send(event).is_ok() {
            self.1.wake();
        }
    }

    fn pipe(
        &self,
        stream: impl Read + Send + 'static,
        token: String,
        escaped: String,
    ) -> thread::JoinHandle<()> {
        let out = self.clone();
        thread::spawn(move || {
            for mut line in BufReader::new(stream).lines().map_while(Result::ok) {
                if !token.is_empty() {
                    line = line.replace(&escaped, "***").replace(&token, "***");
                }
                out.post(Event::Log(line));
            }
        })
    }
}

fn launch(dir: &Path, c: &Config, active: &[&Rule], escaped: &str) -> io::Result<Child> {
    atomic(&dir.join("frpc.toml"), &c.template(active))?;
    let sibling = env::current_exe()?.with_file_name("frpc");
    let mut cmd = Command::new(if sibling.is_file() {
        sibling
    } else {
        PathBuf::from("frpc")
    });
    cmd.arg("-c")
        .arg(dir.join("frpc.toml"))
        .env("FRPTRAY_TOKEN", escaped)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let parent = std::process::id();
    // Only async-signal-safe syscalls after fork. Check for parent death before prctl.
    unsafe {
        cmd.pre_exec(move || {
            if libc::prctl(
                libc::PR_SET_PDEATHSIG,
                libc::SIGKILL as libc::c_ulong,
                0,
                0,
                0,
            ) != 0
            {
                return Err(io::Error::last_os_error());
            }
            if libc::getppid() as u32 != parent {
                return Err(io::Error::from_raw_os_error(libc::ECHILD));
            }
            Ok(())
        });
    }
    cmd.spawn()
}

fn supervise(dir: PathBuf, c: Config, stop: Receiver<()>, out: Output) {
    let enabled: Vec<_> = c.rules.iter().filter(|r| r.enabled).collect();
    if enabled.is_empty() {
        return out.post(Event::Done("没有启用的映射".into()));
    }
    let escaped = c.token.replace('\\', "\\\\").replace('"', "\\\"");
    loop {
        out.post(Event::Status("检测本地端口".into()));
        let mut active = Vec::new();
        for &r in &enabled {
            if stop.try_recv().is_ok() {
                return;
            }
            if reachable(r) {
                active.push(r);
            } else {
                out.post(Event::Log(format!(
                    "{} 本地端口不可用，已跳过。服务就绪后请重启映射。",
                    r.name
                )));
            }
        }
        if stop.try_recv().is_ok() {
            return;
        }
        let reason = if active.is_empty() {
            "本地端口不可用".into()
        } else {
            let mut child = match launch(&dir, &c, &active, &escaped) {
                Ok(child) => child,
                Err(e) => return out.post(Event::Done(format!("启动 frpc 失败：{e}"))),
            };
            out.post(Event::Status(format!(
                "连接中 · {}/{} 条映射可用",
                active.len(),
                enabled.len()
            )));
            let stdout = out.pipe(
                child.stdout.take().unwrap(),
                c.token.clone(),
                escaped.clone(),
            );
            let stderr = out.pipe(
                child.stderr.take().unwrap(),
                c.token.clone(),
                escaped.clone(),
            );
            let result = loop {
                if !matches!(
                    stop.recv_timeout(Duration::from_millis(200)),
                    Err(RecvTimeoutError::Timeout)
                ) {
                    let _ = child.kill();
                    let _ = child.wait();
                    return;
                }
                match child.try_wait() {
                    Ok(Some(status)) => break format!("frpc 已退出：{status}"),
                    Ok(None) => {}
                    Err(e) => {
                        let _ = child.kill();
                        let _ = child.wait();
                        return out.post(Event::Done(e.to_string()));
                    }
                }
            };
            let _ = stdout.join();
            let _ = stderr.join();
            result
        };
        if !c.retry {
            return out.post(Event::Done(reason));
        }
        out.post(Event::Status(format!("{reason}，15 秒后重试")));
        if !matches!(
            stop.recv_timeout(Duration::from_secs(15)),
            Err(RecvTimeoutError::Timeout)
        ) {
            return;
        }
    }
}

pub struct Session {
    stop: Sender<()>,
    worker: Option<thread::JoinHandle<()>>,
    pub messages: Receiver<Event>,
    pub total: usize,
}

impl Session {
    pub fn start(dir: PathBuf, c: Config, wake: Waker) -> Self {
        let total = c.rules.iter().filter(|r| r.enabled).count();
        let (stop, rx) = mpsc::channel();
        let (tx, messages) = mpsc::channel();
        let worker = thread::spawn(move || supervise(dir, c, rx, Output(tx, wake)));
        Self {
            stop,
            worker: Some(worker),
            messages,
            total,
        }
    }
}

impl Drop for Session {
    fn drop(&mut self) {
        let _ = self.stop.send(());
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}
