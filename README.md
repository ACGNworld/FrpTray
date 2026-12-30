# FrpTray for Linux

简体中文 · [English](README.en.md) · [Windows 版](https://github.com/ACGNworld/FrpTray/tree/main#readme)

用 Rust 和 CPUI 编写的 Linux 桌面托盘程序。通过一个 `frpc` 管理多条 TCP 映射，支持逐条启停、端口检测、登录自启和失败重试。首次启动不会联网，需要自备 `frps` 服务器。

## 下载与安装

打开 [Linux 发布列表](https://github.com/ACGNworld/FrpTray/releases?q=linux-v)，选择最新的 `linux-v` 版本，在 **Assets** 中按系统下载一个包。当前支持 **x86_64 / amd64**，构建环境为 Ubuntu 22.04，建议使用 glibc 2.35 或更高版本。各包都包含官方 Linux `frpc` 0.72.1。

| 系统 | 下载文件 | 安装或运行 |
| --- | --- | --- |
| Ubuntu、Debian、Linux Mint | `.deb` | 用软件中心打开并安装，或执行 `sudo apt install ./frptray_*.deb` |
| Fedora、openSUSE | `.rpm` | 用系统软件安装器打开，或执行 `sudo dnf install ./frptray-*.rpm` / `sudo zypper install ./frptray-*.rpm` |
| Arch Linux、EndeavourOS | `.pkg.tar.zst` | `sudo pacman -U ./frptray-*.pkg.tar.zst`。也可单独下载同一版本的 `PKGBUILD`，在空目录中运行 `makepkg -si` |
| 免安装 | `.AppImage` | 在文件属性中允许作为程序执行，然后双击。若系统禁用 FUSE，可用 `./FrpTray-*.AppImage --appimage-extract-and-run` |
| 仅为当前用户安装 | `FrpTray-linux-x64.tar.gz` | 解压，在目录中运行 `sh install.sh`，无需 sudo。卸载用 `sh install.sh uninstall` |

安装后从应用菜单搜索 **FrpTray**。AppImage 直接从文件打开，请将它放在固定位置。可使用同一 Release 的 `SHA256SUMS` 核对下载文件。GitHub 自动生成的 `Source code` 仅供源码构建。

## 使用

1. 填写 frps 主机名或 IP、控制端口（默认 `7000`）和可选 Token。使用 Token 需要 `secret-tool` 和已解锁的 Secret Service 密钥环；Debian/Ubuntu 安装 `libsecret-tools`，Arch/Fedora 安装 `libsecret`。
2. 每行填写唯一名称、本地地址、本地端口和远程端口。点“检测”检查本地服务，点“启动”保存并连接。启用的远程端口不能重复或占用控制端口。
3. 运行中点“保存并重启”应用修改。“保存并停止”会断开连接。启动时跳过未就绪的本地服务，就绪后请重启映射。全部不可用或 frpc 退出时可每 15 秒重试，手动停止会取消重试。
4. 支持 X11 和 Wayland。关闭窗口后从托盘重新打开，使用“退出”停止 frpc。GNOME 可安装 AppIndicator 扩展；没有可用托盘时关闭窗口即退出。“登录时启动”和“启动时连接”分别设置。

配置和日志默认在 `~/.config/frptray/`，遵循 `XDG_CONFIG_HOME`。Token 由桌面密钥环保存，通过子进程环境传递。Linux 版使用独立配置，不能解密 Windows DPAPI 数据。

**安全提示：** Token 用于 frpc 向 frps 认证，访问映射端口的用户仍需单独鉴权。请限制远端防火墙来源，并为服务配置 HTTPS 或 VPN。

## 开发与发布

源码位于 [linux/](linux/)。安装稳定版 Rust、C 编译器、pkg-config 和 Fontconfig 开发包后执行：

```sh
cd linux
cargo build --release --locked
cargo test --locked
```

将官方 Linux `frpc` 放到 `target/release/` 或 `PATH`。如果 `PATH` 中同时包含 `frps` 和 `frpc`，可运行 `cargo test --locked -- --include-ignored` 验证真实回环转发。详见 [构建说明](linux/README.md)。

[GitHub Actions](.github/workflows/linux.yml) 在推送 Linux 源码、修改打包流程或提交相关 PR 时构建和测试。发布时更新 `linux/Cargo.toml` 和 `linux/Cargo.lock` 的版本，先推送 `linux-rust` 分支，再单独推送对应的 `linux-vX.Y.Z` 标签。全部包构建并通过校验后，工作流会创建独立的 Linux Release。

源码采用 [MPL-2.0](LICENSE)。随包分发的 [frp](https://github.com/fatedier/frp) 采用 [Apache-2.0](LICENSE-frp.txt)，见 [NOTICE](NOTICE)。
