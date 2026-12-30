use serde::{Deserialize, Serialize};
use std::{
    collections::HashSet,
    env, fs,
    io::{self, Write},
    net::IpAddr,
    os::unix::fs::{DirBuilderExt, OpenOptionsExt},
    path::{Path, PathBuf},
    process::{Command, Stdio},
};

#[derive(Clone, Serialize, Deserialize)]
pub struct Rule {
    pub enabled: bool,
    pub name: String,
    pub local: String,
    pub source: String,
    pub target: String,
}

impl Default for Rule {
    fn default() -> Self {
        Self {
            enabled: true,
            name: "example".into(),
            local: "127.0.0.1".into(),
            source: "8080".into(),
            target: "8080".into(),
        }
    }
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Config {
    pub server: String,
    pub port: String,
    pub login: bool,
    pub connect: bool,
    pub retry: bool,
    pub rules: Vec<Rule>,
    has_token: bool,
    #[serde(skip)]
    pub token: String,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            server: String::new(),
            port: "7000".into(),
            login: false,
            connect: false,
            retry: true,
            rules: vec![Rule::default()],
            token: String::new(),
            has_token: false,
        }
    }
}

pub fn host(s: &str) -> bool {
    s.parse::<IpAddr>().is_ok()
        || (s.len() <= 253
            && s.strip_suffix('.').unwrap_or(s).split('.').all(|part| {
                (1..=63).contains(&part.len())
                    && !part.starts_with('-')
                    && !part.ends_with('-')
                    && part.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
            }))
}

pub fn port(s: &str) -> Result<u16, String> {
    s.parse::<u16>()
        .ok()
        .filter(|p| *p != 0)
        .ok_or_else(|| "端口范围为 1–65535".into())
}

impl Config {
    pub fn validate(&self) -> Result<(), String> {
        if !host(&self.server) {
            return Err("请填写服务器 IP 或主机名，不含协议和端口".into());
        }
        if self.token.chars().any(char::is_control) {
            return Err("Token 不能包含控制字符".into());
        }
        let mut ports = HashSet::from([port(&self.port)?]);
        let mut names = HashSet::new();
        for (i, r) in self.rules.iter().enumerate() {
            let row = i + 1;
            if !(1..=64).contains(&r.name.len())
                || !r
                    .name
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b"_.-".contains(&b))
            {
                return Err(format!(
                    "第 {row} 行：名称限 1–64 位英文字母、数字、点、横线或下划线"
                ));
            }
            if !names.insert(r.name.to_ascii_lowercase()) {
                return Err(format!("第 {row} 行：名称重复"));
            }
            if !host(&r.local) {
                return Err(format!("第 {row} 行：本地地址无效"));
            }
            port(&r.source).map_err(|e| format!("第 {row} 行：{e}"))?;
            let target = port(&r.target).map_err(|e| format!("第 {row} 行：{e}"))?;
            if r.enabled && !ports.insert(target) {
                return Err(format!("第 {row} 行：远程端口冲突"));
            }
        }
        Ok(())
    }

    // Only validated names/hosts and normalized numbers enter the frpc template.
    pub fn template(&self, active: &[&Rule]) -> String {
        let mut text = format!(
            "serverAddr = \"{}\"\nserverPort = {}\nloginFailExit = true\nlog.disablePrintColor = true\n",
            self.server,
            port(&self.port).unwrap()
        );
        if !self.token.is_empty() {
            text.push_str("auth.method = \"token\"\nauth.token = \"{{ .Envs.FRPTRAY_TOKEN }}\"\n");
        }
        for r in active {
            text.push_str(&format!(
                "\n[[proxies]]\nname = \"{}\"\ntype = \"tcp\"\nlocalIP = \"{}\"\nlocalPort = {}\nremotePort = {}\n",
                r.name, r.local, port(&r.source).unwrap(), port(&r.target).unwrap()
            ));
        }
        text
    }
}

pub fn atomic(path: &Path, text: &str) -> io::Result<()> {
    let tmp = path.with_extension("tmp");
    if tmp.is_file() {
        fs::remove_file(&tmp)?;
    }
    let mut file = fs::OpenOptions::new()
        .create_new(true)
        .write(true)
        .mode(0o600)
        .open(&tmp)?;
    file.write_all(text.as_bytes())?;
    file.sync_all()?;
    fs::rename(tmp, path)
}

fn secret(action: &str, token: &str) -> Result<String, String> {
    let fail = "无法访问 Token，请检查 secret-tool 和桌面密钥环是否已解锁";
    let mut cmd = Command::new("secret-tool");
    cmd.arg(action);
    if action == "store" {
        cmd.arg("--label=FrpTray");
    }
    let mut child = cmd
        .args(["application", "io.github.acgnworld.FrpTray"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .map_err(|_| fail)?;
    child
        .stdin
        .take()
        .unwrap()
        .write_all(token.as_bytes())
        .map_err(|_| fail)?;
    let out = child.wait_with_output().map_err(|_| fail)?;
    if !out.status.success() {
        return Err(fail.into());
    }
    String::from_utf8(out.stdout).map_err(|_| fail.into())
}

pub struct Store {
    pub dir: PathBuf,
    autostart: PathBuf,
    _lock: fs::File,
}

impl Store {
    pub fn open() -> io::Result<Self> {
        let root = env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .filter(|p| p.is_absolute())
            .or_else(|| env::home_dir().map(|p| p.join(".config")))
            .ok_or_else(|| io::Error::other("找不到用户配置目录"))?;
        let dir = root.join("frptray");
        fs::DirBuilder::new()
            .recursive(true)
            .mode(0o700)
            .create(&dir)?;
        let lock = fs::File::create(dir.join("lock"))?;
        lock.try_lock()
            .map_err(|_| io::Error::other("FrpTray 已在运行，请从托盘打开"))?;
        Ok(Self {
            dir,
            autostart: root.join("autostart/frptray.desktop"),
            _lock: lock,
        })
    }

    pub fn load(&self) -> Result<Config, String> {
        let path = self.dir.join("settings.toml");
        if !path.exists() {
            return Ok(Config::default());
        }
        let mut c: Config = toml::from_str(&fs::read_to_string(path).map_err(|e| e.to_string())?)
            .map_err(|e| e.to_string())?;
        if c.has_token {
            c.token = secret("lookup", "")?;
        }
        c.validate()?;
        Ok(c)
    }

    pub fn save(&self, c: &mut Config) -> Result<(), String> {
        c.validate()?;
        let err = |e: io::Error| e.to_string();
        let desktop = if c.login {
            let mut exe = env::current_exe().map_err(err)?;
            // AppImage mounts the executable in a temporary directory for each run.
            if let (Some(root), Some(image)) = (env::var_os("APPDIR"), env::var_os("APPIMAGE"))
                && exe == Path::new(&root).join("usr/lib/frptray/frptray")
                && Path::new(&image).is_absolute()
            {
                exe = PathBuf::from(image);
            }
            let exe = exe
                .to_str()
                .filter(|s| !s.contains(['\n', '\r', '`', '"', '$', '\\']))
                .ok_or("程序路径不适合登录启动")?
                .replace('%', "%%");
            fs::create_dir_all(self.autostart.parent().unwrap()).map_err(err)?;
            Some(format!(
                "[Desktop Entry]\nType=Application\nName=FrpTray\nExec=\"{exe}\" --tray\nTerminal=false\n"
            ))
        } else {
            None
        };
        if !c.token.is_empty() {
            secret("store", &c.token)?;
        } else if c.has_token {
            secret("clear", "")?;
        }
        c.has_token = !c.token.is_empty();
        atomic(
            &self.dir.join("settings.toml"),
            &toml::to_string(c).map_err(|e| e.to_string())?,
        )
        .map_err(err)?;
        if let Some(entry) = desktop {
            atomic(&self.autostart, &entry).map_err(err)?;
        } else if self.autostart.exists() {
            fs::remove_file(&self.autostart).map_err(err)?;
        }
        Ok(())
    }
}
