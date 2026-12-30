#!/bin/sh
set -eu
cd "$(dirname "$0")"
data=${XDG_DATA_HOME:-"$HOME/.local/share"}
id=io.github.acgnworld.FrpTray
dest=$data/frptray
menu=$data/applications/$id.desktop
icon=$data/icons/hicolor/256x256/apps/$id.png
case "$data" in
    /*) ;;
    *) echo "XDG_DATA_HOME 必须为绝对路径" >&2; exit 1 ;;
esac
case "$data" in
    *['"$`\%']*|*[[:cntrl:]]*) echo "应用目录含不支持的特殊字符" >&2; exit 1 ;;
esac

case "${1:-install}" in
install)
    src=.
    if [ ! -x ./frptray ]; then src=target/release; fi
    if [ ! -x "$src/frptray" ] || [ ! -x "$src/frpc" ]; then
        echo "请先将 frptray 和 Linux 版 frpc 放在同一目录。" >&2
        exit 1
    fi
    install -d "$dest" "$(dirname "$menu")" "$(dirname "$icon")"
    install -m755 "$src/frptray" "$src/frpc" "$dest/"
    install -m644 frptray.png "$icon"
    cat > "$menu" <<EOF
[Desktop Entry]
Type=Application
Name=FrpTray
Comment=Manage frp TCP tunnels
Comment[zh_CN]=管理 frp TCP 端口映射
Exec="$dest/frptray"
Icon=$id
Terminal=false
Categories=Network;
Keywords=frp;frpc;TCP;
Keywords[zh_CN]=frp;frpc;TCP;端口映射;内网穿透;
StartupWMClass=$id
EOF
    echo "已安装到 $dest，可从应用菜单启动 FrpTray。"
    ;;
uninstall)
    rm -f "$menu" "$icon" "$dest/frptray" "$dest/frpc"
    rmdir "$dest" 2>/dev/null || :
    startup=${XDG_CONFIG_HOME:-"$HOME/.config"}/autostart/frptray.desktop
    if [ -f "$startup" ] && grep -Fxq "Exec=\"$dest/frptray\" --tray" "$startup"; then
        rm "$startup"
    fi
    echo "已卸载，保留用户配置、日志和密钥环中的 Token。"
    ;;
*) echo "用法：sh install.sh [install|uninstall]" >&2; exit 1 ;;
esac
if command -v update-desktop-database >/dev/null; then
    update-desktop-database "$data/applications"
fi
