# FrpTray for Linux

Rust + CPUI 桌面客户端。一个 `frpc` 进程管理多条 TCP 映射，首次运行不会自动连接。图标由仓库中的 `FrpTray.ico` 导出。

## 安装到应用菜单

解压完整包后，在解压目录执行一次 `sh install.sh`，即可从应用菜单搜索 **FrpTray** 启动，也可以将它固定到任务栏。安装仅对当前用户生效，无需 sudo。程序和 frpc 默认复制到 `~/.local/share/frptray/`，安装后可移动或删除解压目录。

更新时先从托盘退出，再从新版目录重新安装。卸载时运行 `sh install.sh uninstall`，保留配置、日志和密钥环中的 Token。源码目录也可使用此脚本，请先将编译好的 `frptray` 和官方 Linux `frpc` 放入 `linux/target/release/`。

## 免安装运行

在 Linux 图形桌面解压完整包，进入目录执行 `./frptray`。完整包包含 Linux x86_64 版 `frpc`。自行构建时，请把对应架构的 [官方 frpc](https://github.com/fatedier/frp/releases/tag/v0.72.1) 放到 `frptray` 同目录，或安装到 `PATH`。同目录优先，请使用可信目录。Windows 的 `frpc.exe` 无法使用。

- 需要 X11 或 Wayland、系统中文字体。托盘使用 D-Bus StatusNotifierItem，GNOME 可安装 AppIndicator 扩展。托盘可用时关闭窗口会保留后台进程，从托盘重新打开；无托盘时关闭窗口即退出。
- 使用 Token 需要 `secret-tool`（Debian/Ubuntu：`libsecret-tools`，Arch：`libsecret`）和已解锁的 Secret Service 密钥环。Token 通过标准输入交给密钥环，通过子进程环境传给 frpc。密钥环不可用时不会回退到明文保存。
- 填写自己的 frps 地址、端口和可选 Token。每行填写唯一映射名、本地地址、本地端口和远程端口。启用的远程端口不能重复或占用控制端口。“检测”只检查本地 TCP 连通性。请为服务单独配置身份验证和防火墙，frp Token 不保护访问映射端口的客户端。
- “启动”保存并连接；运行中可“保存并重启”或“保存并停止”。本地服务不可用时跳过对应映射，服务就绪后请重启映射。全部不可用或 frpc 退出时可每 15 秒重试。手动停止或退出取消重试，管理程序异常终止时 Linux 会终止 frpc。
- “登录时启动”写入 `$XDG_CONFIG_HOME/autostart/frptray.desktop`，带 `--tray` 参数启动。“启动时连接”单独设置。移动程序后请重新保存。
- 配置、运行时生成的 `frpc.toml` 和日志位于 `$XDG_CONFIG_HOME/frptray/`，默认 `~/.config/frptray/`。日志时间为 UTC，512 KiB 轮转，保留一份备份。Linux 版使用独立配置，无法读取 Windows DPAPI 密钥。

## 从源码构建

在 `linux/` 下使用当前稳定版 Rust、C 编译器、pkg-config 和 Fontconfig 开发包：

```sh
cargo build --release --locked
./target/release/frptray
```

仅需管理程序时使用 `target/release/frptray`。制作完整 x86_64 包时，先下载官方 `frp_0.72.1_linux_amd64.tar.gz`，再执行：

```sh
sh package.sh /path/to/frp_0.72.1_linux_amd64.tar.gz
```

脚本会验证官方 SHA-256，在 `target/` 下生成 `FrpTray-linux-x64.tar.gz`。二进制依赖构建环境的系统库，较旧发行版建议本地构建。

## 测试

```sh
cargo test --locked
# 将官方 Linux frpc 和 frps 放入 PATH，包含回环转发测试：
cargo test --locked -- --include-ignored
```

源码采用 MPL-2.0，见 [FrpTray 仓库](https://github.com/ACGNworld/FrpTray/tree/linux-rust)。frp 采用 Apache-2.0，完整包附带 `LICENSE-frp.txt`。
