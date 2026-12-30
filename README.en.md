# FrpTray for Linux

English · [简体中文](README.md) · [Windows edition](https://github.com/ACGNworld/FrpTray/blob/main/README.en.md)

Manage multiple TCP mappings through a single `frpc` process from a Linux desktop tray. Built with Rust and CPUI. Bring your own `frps` server. FrpTray does not connect on first launch.

## Download and install

Choose the newest `linux-v` release under [Linux releases](https://github.com/ACGNworld/FrpTray/releases?q=linux-v). Open **Assets** and download one package for **x86_64 / amd64**. Builds target Ubuntu 22.04 (glibc 2.35 or newer) and include the official Linux `frpc` 0.72.1. Check your download against `SHA256SUMS`.

| System | Asset | Installation |
| --- | --- | --- |
| Ubuntu, Debian, Linux Mint | `.deb` | Open with your software installer or run `sudo apt install ./frptray_*.deb` |
| Fedora, openSUSE | `.rpm` | Open with your software installer or run `sudo dnf install ./frptray-*.rpm` or `sudo zypper install ./frptray-*.rpm` |
| Arch Linux, EndeavourOS | `.pkg.tar.zst` | `sudo pacman -U ./frptray-*.pkg.tar.zst`. Alternatively download `PKGBUILD` into an empty directory and run `makepkg -si` |
| Portable | `.AppImage` | Allow execution in file properties and double-click. Without FUSE, run `./FrpTray-*.AppImage --appimage-extract-and-run` |
| Current user only | `FrpTray-linux-x64.tar.gz` | Extract and run `sh install.sh` without sudo. Uninstall with `sh install.sh uninstall` |

Launch **FrpTray** from the applications menu or open the AppImage directly. Keep the AppImage in a stable location if you enable login startup.

## Usage

1. Enter your frps hostname or IP, control port (default `7000`) and optional token. Token storage requires `secret-tool` and an unlocked Secret Service keyring. Install `libsecret-tools` on Debian/Ubuntu or `libsecret` on Arch/Fedora.
2. Give each mapping a unique name, local address, local port and remote port. Enabled remote ports must be unique and different from the control port. Use 检测 to test the local TCP service and 启动 to save and start.
3. 保存并重启 applies edits and restarts frpc. 保存并停止 saves and disconnects. Unavailable local services are skipped until restart. If all are unavailable or frpc exits, the optional retry runs every 15 seconds. Stopping cancels retries.
4. On X11 and Wayland, closing the window keeps FrpTray in the tray when available. Without a tray it exits. GNOME users may need the AppIndicator extension. Startup at login and automatic connection are independent options.

Settings and logs live in `$XDG_CONFIG_HOME/frptray/` (default `~/.config/frptray/`). Tokens are stored in the desktop keyring and passed through the child environment. Windows DPAPI secrets cannot be imported. The token authenticates frpc to frps. Protect each exposed service with separate access controls and firewall rules.

## Build and release

With stable Rust, a C compiler, pkg-config and Fontconfig development headers installed:

```sh
cd linux
cargo build --release --locked
cargo test --locked
```

Put Linux `frpc` next to `target/release/frptray` or on `PATH`. With both `frps` and `frpc` on `PATH`, `cargo test --locked -- --include-ignored` tests real loopback forwarding.

[GitHub Actions](.github/workflows/linux.yml) builds packages on relevant pushes and pull requests to `linux-rust`. Update the version in `linux/Cargo.toml` and `linux/Cargo.lock`, push the branch, then push a matching `linux-vX.Y.Z` tag separately to publish a Linux release after verification.

FrpTray is licensed under [MPL-2.0](LICENSE). Bundled [frp](https://github.com/fatedier/frp) is licensed under [Apache-2.0](LICENSE-frp.txt). See [NOTICE](NOTICE).
