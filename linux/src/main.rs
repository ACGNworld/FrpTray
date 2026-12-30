mod client;
mod config;
#[cfg(test)]
mod tests;

use client::{Event, Session};
use config::{Config, Rule, Store};
use cpui::{App, AppControl, Bitmap, IconName, Options, Ui, Waker, Window};
use ksni::blocking::TrayMethods;
use std::{
    collections::{HashSet, VecDeque},
    fs,
    io::Write,
    os::unix::fs::OpenOptionsExt,
    sync::mpsc::{self, Receiver, Sender},
    time::SystemTime,
};

const ICON: &[u8] = include_bytes!("../icon.rgba");

enum Action {
    Show,
    Start,
    Stop,
    Quit,
    Offline,
    Report(String),
}

#[derive(Clone)]
struct Bus(Sender<Action>, Waker);
impl Bus {
    fn send(&self, a: Action) {
        let _ = self.0.send(a);
        self.1.wake();
    }
}

impl ksni::Tray for Bus {
    fn id(&self) -> String {
        "frptray".into()
    }
    fn title(&self) -> String {
        "FrpTray".into()
    }
    fn icon_pixmap(&self) -> Vec<ksni::Icon> {
        let mut data = ICON.to_vec();
        for pixel in data.as_chunks_mut::<4>().0 {
            pixel.rotate_right(1);
        }
        vec![ksni::Icon {
            width: 48,
            height: 48,
            data,
        }]
    }
    fn activate(&mut self, _: i32, _: i32) {
        self.send(Action::Show);
    }
    fn watcher_offline(&self, _: ksni::OfflineReason) -> bool {
        self.send(Action::Offline);
        false
    }
    fn menu(&self) -> Vec<ksni::MenuItem<Self>> {
        fn item(label: &str, action: fn() -> Action) -> ksni::MenuItem<Bus> {
            ksni::menu::StandardItem {
                label: label.into(),
                activate: Box::new(move |b: &mut Bus| b.send(action())),
                ..Default::default()
            }
            .into()
        }
        vec![
            item("打开 FrpTray", || Action::Show),
            item("启动", || Action::Start),
            item("停止", || Action::Stop),
            ksni::MenuItem::Separator,
            item("退出", || Action::Quit),
        ]
    }
}

struct Manager {
    store: Store,
    config: Config,
    load_error: Option<String>,
    session: Option<Session>,
    connected: HashSet<String>,
    status: String,
    log: VecDeque<String>,
    tx: Sender<Action>,
    rx: Receiver<Action>,
    tray: Option<ksni::blocking::Handle<Bus>>,
    initialized: bool,
    background: bool,
}

fn options() -> Options {
    Options::new("FrpTray")
        .app_id("io.github.acgnworld.FrpTray")
        .size(940, 700)
        .min_size(840, 570)
        .icon(Bitmap::from_rgba(48, 48, ICON).unwrap())
}

impl Manager {
    fn log(&mut self, msg: impl AsRef<str>) {
        let t = SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs()
            % 86400;
        let line = format!(
            "{:02}:{:02}:{:02}  {}",
            t / 3600,
            t / 60 % 60,
            t % 60,
            msg.as_ref()
        );
        let path = self.store.dir.join("frpc.log");
        if path.metadata().is_ok_and(|m| m.len() >= 524288) {
            let _ = fs::rename(&path, self.store.dir.join("frpc.log.1"));
        }
        if let Ok(mut f) = fs::OpenOptions::new()
            .create(true)
            .append(true)
            .mode(0o600)
            .open(path)
        {
            let _ = writeln!(f, "{line}");
        }
        self.log.push_front(line);
        self.log.truncate(250);
    }

    fn status(&mut self, s: impl Into<String>) {
        let s = s.into();
        self.log(&s);
        self.status = s;
        self.connected.clear();
    }

    fn stop(&mut self) {
        self.session = None;
        self.status("已停止");
    }

    fn start(&mut self, wake: Waker) {
        self.session = None;
        self.session = Some(Session::start(
            self.store.dir.clone(),
            self.config.clone(),
            wake,
        ));
    }

    fn save(&mut self, start: bool, wake: Waker) {
        match self.store.save(&mut self.config) {
            Err(e) => self.log(format!("保存失败：{e}")),
            Ok(()) if start => self.start(wake),
            Ok(()) => {
                self.session = None;
                self.status("配置已保存 · 已停止");
            }
        }
    }

    fn receive(&mut self, event: Event) {
        match event {
            Event::Status(s) => self.status(s),
            Event::Done(s) => {
                self.session = None;
                self.status(s);
            }
            Event::Log(line) => {
                if let Some((prefix, result)) = line.rsplit_once("] start ")
                    && let Some((_, name)) = prefix.rsplit_once('[')
                    && (result.starts_with("proxy success")
                        || result.starts_with("error")
                        || result.starts_with("proxy error"))
                {
                    if result.starts_with("proxy success") {
                        self.connected.insert(name.into());
                    } else {
                        self.connected.remove(name);
                    }
                    self.status = format!(
                        "已连接 {}/{}",
                        self.connected.len(),
                        self.session.as_ref().unwrap().total
                    );
                } else if line.contains("try to connect")
                    || line.contains("connection closed")
                    || line.contains("connect to server error")
                {
                    self.connected.clear();
                    self.status = "连接中 / 重连中".into();
                }
                self.log(line);
            }
        }
    }

    fn mappings(&mut self, ui: &mut Ui<'_>, bus: &Bus) {
        ui.row().w_fill().gap(8).children(|ui| {
            ui.heading("TCP 映射");
            ui.spacer();
            if ui
                .button("新增映射")
                .icon(IconName::Plus)
                .outline()
                .clicked()
            {
                self.config.rules.push(Rule {
                    name: String::new(),
                    source: String::new(),
                    target: String::new(),
                    ..Rule::default()
                });
            }
        });
        ui.row().w_fill().gap(10).px(10).children(|ui| {
            for (s, w) in [
                ("启用", 42),
                ("名称", 148),
                ("本地地址", 200),
                ("本地端口", 94),
                ("远程端口", 94),
            ] {
                ui.text(s).muted().w(w);
            }
        });
        let mut remove = None;
        ui.scroll()
            .fill()
            .bordered()
            .rounded_md()
            .p(10)
            .gap(8)
            .children(|ui| {
                if self.config.rules.is_empty() {
                    ui.text("暂无映射，点击右上方新增映射。").muted();
                }
                for (i, r) in self.config.rules.iter_mut().enumerate() {
                    ui.key(i, |ui| {
                        ui.row().w_fill().gap(10).children(|ui| {
                            ui.row().w(42).children(|ui| {
                                ui.checkbox(&mut r.enabled, "");
                            });
                            ui.text_input(&mut r.name).placeholder("名称").w(148);
                            ui.text_input(&mut r.local).w(200);
                            ui.text_input(&mut r.source).w(94);
                            ui.text_input(&mut r.target).w(94);
                            ui.spacer();
                            if ui.button("检测").outline().clicked() {
                                let r = r.clone();
                                let bus = bus.clone();
                                std::thread::spawn(move || {
                                    let state = if !config::host(&r.local)
                                        || config::port(&r.source).is_err()
                                    {
                                        "地址或端口无效"
                                    } else if client::reachable(&r) {
                                        "可连接"
                                    } else {
                                        "无法连接"
                                    };
                                    bus.send(Action::Report(format!(
                                        "{}:{} {state}",
                                        r.local, r.source
                                    )));
                                });
                            }
                            if ui.button("删除").ghost().clicked() {
                                remove = Some(i);
                            }
                        })
                    });
                }
            });
        if let Some(i) = remove {
            self.config.rules.remove(i);
        }
    }
}

impl App for Manager {
    fn update(&mut self, app: &mut AppControl<'_>) {
        if !self.initialized {
            self.initialized = true;
            self.tray = Bus(self.tx.clone(), app.waker()).spawn().ok();
            if self.tray.is_none() {
                self.log("托盘不可用，关闭窗口将退出程序");
            }
            if !self.background || self.tray.is_none() || self.load_error.is_some() {
                app.open_window(Window::MAIN, options());
            }
            if self.config.connect {
                self.start(app.waker());
            }
        } else if app.windows().is_empty() && self.tray.is_none() {
            app.quit();
        }
        while let Ok(action) = self.rx.try_recv() {
            match action {
                Action::Show | Action::Offline => {
                    if matches!(action, Action::Offline) {
                        self.tray = None;
                        self.log("托盘已断开，关闭窗口将退出程序");
                    }
                    if app.windows().is_empty() {
                        app.open_window(Window::MAIN, options());
                    } else {
                        app.focus_window(Window::MAIN);
                    }
                }
                Action::Start if self.session.is_none() && self.load_error.is_none() => {
                    self.save(true, app.waker())
                }
                Action::Start => {}
                Action::Stop => self.stop(),
                Action::Quit => {
                    self.stop();
                    app.quit();
                    return;
                }
                Action::Report(s) => self.log(s),
            }
        }
        while let Some(e) = self
            .session
            .as_ref()
            .and_then(|s| s.messages.try_recv().ok())
        {
            self.receive(e);
        }
    }

    fn ui(&mut self, ui: &mut Ui<'_>) {
        let bus = Bus(self.tx.clone(), ui.waker());
        ui.column().fill().p(22).gap(12).children(|ui| {
            ui.row().w_fill().gap(12).children(|ui| {
                ui.title("FrpTray");
                ui.text(&self.status).muted().truncate();
                ui.spacer();
                if ui.button("退出").ghost().clicked() {
                    bus.send(Action::Quit);
                }
            });
            if let Some(error) = &self.load_error {
                ui.heading("无法加载配置");
                ui.text(error);
                ui.text(format!("配置目录：{}", self.store.dir.display()))
                    .muted();
                if ui.button("重新加载").primary().clicked() {
                    match self.store.load() {
                        Ok(config) => {
                            self.config = config;
                            self.load_error = None;
                            if self.config.connect {
                                self.start(ui.waker());
                            }
                        }
                        Err(e) => self.load_error = Some(e),
                    }
                }
                return;
            }
            ui.row().w_fill().gap(12).children(|ui| {
                ui.text("服务器");
                ui.text_input(&mut self.config.server)
                    .placeholder("frps 主机名或 IP")
                    .w(244);
                ui.text("端口");
                ui.text_input(&mut self.config.port).w(86);
                ui.text("Token");
                ui.text_input(&mut self.config.token)
                    .placeholder("可选 · 保存到密钥环")
                    .password()
                    .revealable();
            });
            ui.row().gap(22).children(|ui| {
                ui.checkbox(&mut self.config.login, "登录时启动");
                ui.checkbox(&mut self.config.connect, "启动时连接");
                ui.checkbox(&mut self.config.retry, "失败后每 15 秒重试");
            });
            self.mappings(ui, &bus);
            ui.row().w_fill().gap(8).children(|ui| {
                let running = self.session.is_some();
                ui.heading("运行日志");
                ui.text("UTC · 最新在前").muted();
                ui.spacer();
                if ui
                    .button(if running {
                        "保存并停止"
                    } else {
                        "保存配置"
                    })
                    .outline()
                    .clicked()
                {
                    self.save(false, ui.waker());
                }
                if running && ui.button("停止").outline().clicked() {
                    self.stop();
                }
                if ui
                    .button(if running { "保存并重启" } else { "启动" })
                    .primary()
                    .clicked()
                {
                    self.save(true, ui.waker());
                }
            });
            ui.scroll()
                .w_fill()
                .h(164)
                .bordered()
                .rounded_md()
                .p(10)
                .gap(4)
                .children(|ui| {
                    for line in &self.log {
                        ui.text(line);
                    }
                });
        });
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let store = Store::open()?;
    let (config, load_error) = match store.load() {
        Ok(c) => (c, None),
        Err(e) => (Config::default(), Some(e)),
    };
    let (tx, rx) = mpsc::channel();
    let manager = Manager {
        store,
        config,
        load_error,
        session: None,
        connected: HashSet::new(),
        status: "已停止".into(),
        log: VecDeque::new(),
        tx,
        rx,
        tray: None,
        initialized: false,
        background: std::env::args().any(|arg| arg == "--tray"),
    };
    cpui::run_in_background(options(), manager)?;
    Ok(())
}
