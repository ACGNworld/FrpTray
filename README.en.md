# FrpTray

**Using Linux?** See [FrpTray for Linux](https://github.com/ACGNworld/FrpTray/blob/linux-rust/README.en.md) for downloads and installation instructions. This branch is for Windows.

English | [简体中文](README.md)

[![License: MPL 2.0](https://img.shields.io/badge/License-MPL%202.0-brightgreen.svg)](LICENSE)

Repository: <https://github.com/ACGNworld/FrpTray>

A lightweight Windows tray application that forwards multiple TCP mappings through a single `frpc.exe`. All mappings share the same server address, server port and token. An old single-mapping config is automatically loaded into the first row and converted to a list when saved. `frpc` is managed by a Windows Job Object, so it is terminated by the system when the manager exits normally or crashes.

This project does not provide a public frps server. On first launch the server address is empty; enter your own frps address, port and token.

The repository root already contains a runnable `FrpTray.exe` and the official `frpc.exe`. After cloning, keep both files in the same directory and run `FrpTray.exe` directly — no extra download or compilation is needed.

Security note: Windows Defender previously flagged the official frp 0.72.1 archive as `Trojan:Win32/Kepavll!rfn`. The archive's SHA256 matches the official release value, and it is not yet confirmed whether this is a false positive.

## Release packages

The full package `FrpTray-win-x64.zip` contains the manager, frpc, licenses and documentation. `FrpTray-manager-only.zip` contains only the manager and documentation and cannot establish tunnels on its own. Download them from [GitHub Releases](https://github.com/ACGNworld/FrpTray/releases).

Release packages are produced by the build script and are not committed to the source repository.

## Defaults

- Server address: empty, must be filled in
- Server port: `7000`
- Token: optional; leave empty to disable authentication
- Local service example: `127.0.0.1:8080`
- frp version: `v0.72.1` Windows x64

## Build

Requires .NET Framework 4.8 `csc.exe` (bundled with Windows) and PowerShell.

The repository includes `frpc.exe` and `LICENSE-frp.txt`, so a normal build needs no external downloads:

```powershell
.\build.ps1
```

The script verifies the SHA256 of the bundled `frpc.exe` (`2963409d1b4cdc60b00b36993fae695b2de2c5bebeafec6fdafc7b2c57094583`), compiles the manager, produces `package/`, `FrpTray-manager-only.zip` and `FrpTray-win-x64.zip`, and updates the root `FrpTray.exe`.

To run tests or refresh the frp binaries from the official archive, place `frp_0.72.1_windows_amd64.zip` (from the [frp v0.72.1 release](https://github.com/fatedier/frp/releases/tag/v0.72.1)) in the repository root as `release.zip`, then run:

```powershell
.\build.ps1 -Full
```

The script verifies the SHA256 of `release.zip` (`a84999c49c57a6a984b294b569b4432529a526d3772e213da21eb8a2802f4e25`), extracts it to `vendor/`, and syncs `frpc.exe` and `LICENSE-frp.txt`. `release.zip`, `vendor/`, `package/` and generated archives are not tracked by version control.

After a full build, run `./test.ps1` and `./test-job.ps1` with PowerShell 7. Tests use temporary configs and loopback addresses with local frps/frpc to verify TCP forwarding, restart, abnormal exit and retry cancellation, and Job Object cleanup. Tests never contact public servers.

## Usage

Extract `FrpTray-win-x64.zip` and run `FrpTray.exe`, keeping `frpc.exe` in the same directory. Requires Windows x64 and .NET Framework 4.8. It does not access the network on first launch.

1. Fill in the frps server address, server port and token (if enabled on the server) at the top. Click "新增映射" (Add mapping) or edit the table directly. Each row needs a unique name, local address, local port and remote port. Uncheck a row to keep the rule disabled; select a row and click "删除选中行" (Delete selected row) to remove it. Enabled remote ports must be unique and must not conflict with the server control port.
2. "检测选中端口" only tests a local TCP connection. Verify the service identity and authentication, and restrict each mapping port's source in the remote firewall. The FRP token only authenticates frpc to frps. On untrusted networks, protect client-to-remote access with HTTPS or a VPN as well.
3. Click "启动" (Start) to save and connect. While running, "保存并重启" (Save and restart) applies all changes with a brief interruption. "保存配置" (Save config) stops the current connection. Unavailable local services are skipped at startup while other mappings continue; click "保存并重启" once the skipped service is ready. If all enabled services are unavailable, the retry option applies. Saving an empty list is allowed.
4. Closing the window hides it to the tray; double-click the icon to reopen settings and logs. Exiting from the tray also stops frpc. "登录时启动" (Start on login) and "启动时连接" (Connect on start) are separate options. frpc reconnects on its own after disconnects; with retry enabled, the manager retries every 15 seconds after a child exit or unavailable local port. Manual stop cancels retries.

Configuration and logs are stored in `%LOCALAPPDATA%\FrpTray`; the generated `frpc.toml` is overwritten on each launch. The token is encrypted with the current Windows user's DPAPI and passed to the child process via its environment, never written in plaintext to config or logs. Logs rotate at 512 KiB with one backup.

The server must be running a compatible version of `frps`. If the server enables a token, enter the same token in the UI.

## Contributing

Issues and pull requests are welcome. Please read [CONTRIBUTING.md](CONTRIBUTING.md) first. Report security issues privately as described in [SECURITY.md](SECURITY.md).

## License

This project's source code is licensed under the [Mozilla Public License 2.0](LICENSE).

The bundled frp binaries (`frpc.exe`, `frps.exe`) come from [fatedier/frp](https://github.com/fatedier/frp), copyright fatedier and frp contributors, and are licensed under the Apache License 2.0. See [NOTICE](NOTICE) and `LICENSE-frp.txt` in the full release package.
