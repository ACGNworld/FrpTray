# FrpTray

**使用 Linux？** 请前往 [FrpTray Linux 版](https://github.com/ACGNworld/FrpTray/tree/linux-rust#readme) 查看安装包和使用说明。此分支为 Windows 版。

[English](README.en.md) | 简体中文

[![License: MPL 2.0](https://img.shields.io/badge/License-MPL%202.0-brightgreen.svg)](LICENSE)

仓库：<https://github.com/ACGNworld/FrpTray>

轻量 Windows 托盘程序，通过一个 `frpc.exe` 同时转发多条 TCP 映射。所有映射共用服务器地址、服务器端口和 Token。旧版单条配置会自动载入第一行，在保存时转换为列表。frpc 由 Windows Job Object 管理，管理程序正常退出或异常结束时会由系统回收。

本项目不提供公共 frps 服务器。首次启动时服务器地址为空，需要填写你自己的 frps 地址、端口和 Token。

仓库根目录已包含可直接运行的 `FrpTray.exe` 与官方 `frpc.exe`，克隆后保持两者在同一目录即可直接运行，无需另行下载或编译。

安全提示：Windows Defender 曾对 frp 0.72.1 官方压缩包报告 `Trojan:Win32/Kepavll!rfn`。原包 SHA256 与官方发布值一致，尚未确认是否为误报。

## 发布包

完整包 `FrpTray-win-x64.zip` 包含管理程序、frpc、许可证和说明。`FrpTray-manager-only.zip` 仅含管理程序和说明，无法单独建立隧道。请从 [GitHub Releases](https://github.com/ACGNworld/FrpTray/releases) 下载。

发布包由构建脚本生成，不提交到源码仓库。

## 默认配置

- 服务器地址：留空，需自行填写
- 服务器端口：`7000`
- Token：可选，留空表示不启用鉴权
- 本地服务示例：`127.0.0.1:8080`
- frp 版本：`v0.72.1` Windows x64

## 构建

需要 .NET Framework 4.8 的 `csc.exe`（Windows 自带）和 PowerShell。

仓库自带 `frpc.exe` 和 `LICENSE-frp.txt`，普通构建无需下载外部文件：

```powershell
.\build.ps1
```

脚本会校验仓库内 `frpc.exe` 的 SHA256（`2963409d1b4cdc60b00b36993fae695b2de2c5bebeafec6fdafc7b2c57094583`），编译管理程序并生成 `package/`、`FrpTray-manager-only.zip` 和 `FrpTray-win-x64.zip`，同时更新根目录的 `FrpTray.exe`。

如需运行测试或从官方压缩包刷新 frp 二进制，请先把 `frp_0.72.1_windows_amd64.zip`（来自 [frp v0.72.1 发布页](https://github.com/fatedier/frp/releases/tag/v0.72.1)）放到项目根目录并重命名为 `release.zip`，然后运行：

```powershell
.\build.ps1 -Full
```

脚本会校验 `release.zip` 的 SHA256（`a84999c49c57a6a984b294b569b4432529a526d3772e213da21eb8a2802f4e25`），解压到 `vendor/` 并同步 `frpc.exe` 与 `LICENSE-frp.txt`。`release.zip`、`vendor/`、`package/` 和生成的压缩包均不纳入版本控制。

完整构建后可用 PowerShell 7 运行 `./test.ps1` 和 `./test-job.ps1`。测试使用临时配置和回环地址运行 frps、frpc，验证 TCP 数据转发、重启、异常退出和取消重试，以及 Job Object 回收。测试不使用公网服务器。

## 使用

解压 `FrpTray-win-x64.zip` 后运行 `FrpTray.exe`，保留同目录的 `frpc.exe`。需要 Windows x64 和 .NET Framework 4.8。首次打开不自动联网。

1. 在顶部填写 frps 服务器地址、服务器端口和 Token（如服务端启用）。点击“新增映射”，或直接编辑表格。每行填写唯一名称、本地地址、本地端口和远程端口。取消勾选可保留规则并暂停使用；选中行后点击“删除选中行”。启用的远程端口不能重复或占用服务器控制端口。
2. “检测选中端口”仅测试本地 TCP 连接。请确认服务身份和访问鉴权，并在远端防火墙限制各映射端口的来源。FRP Token 只用于 frpc 向 frps 认证。使用不可信网络时，客户端到远端入口也需要 HTTPS 或 VPN 保护。
3. 点击“启动”保存并连接；运行中点击“保存并重启”应用全部修改，连接会短暂中断。“保存配置”会停止已有连接。启动时跳过不可用的本地服务，其他映射继续启动。跳过的服务就绪后请点击“保存并重启”。若所有启用的服务均不可用，则按重试选项处理。允许保存空列表。
4. 关闭窗口隐藏到托盘，双击图标打开配置和日志。托盘退出同时停止 frpc。登录时启动与启动时连接分别设置。frpc 自身负责掉线重连；勾选重试后，子进程退出或本地端口未就绪会每 15 秒重试。手动停止会取消重试。

配置与日志保存在 `%LOCALAPPDATA%\FrpTray`，生成的 `frpc.toml` 会在启动时覆盖。Token 由当前 Windows 用户的 DPAPI 加密保存，通过子进程环境传递，不会以明文写入配置或日志。日志按 512 KiB 轮转，保留一份备份。

服务器端需要运行兼容版本的 `frps`。如果服务端启用了 Token，请在界面填写相同 Token。

## 参与贡献

欢迎提交 Issue 和 Pull Request，请先阅读 [CONTRIBUTING.md](CONTRIBUTING.md)。安全问题请按 [SECURITY.md](SECURITY.md) 私下报告。

## 许可证

本项目源码基于 [Mozilla Public License 2.0](LICENSE) 开源。

随发布包分发的 frp（`frpc.exe`、`frps.exe`）来自 [fatedier/frp](https://github.com/fatedier/frp)，版权归 fatedier 及 frp contributors 所有，采用 Apache License 2.0，详见 [NOTICE](NOTICE) 与完整发布包中的 `LICENSE-frp.txt`。
