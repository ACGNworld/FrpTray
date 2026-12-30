Name: frptray
Version: %{release_version}
Release: 1
Summary: Desktop tray manager for frp TCP tunnels
License: MPL-2.0 AND Apache-2.0
URL: https://github.com/ACGNworld/FrpTray
ExclusiveArch: x86_64
Requires: /usr/bin/secret-tool
Requires: fontconfig
Requires: libxkbcommon.so.0()(64bit)
Requires: libX11.so.6()(64bit)
Requires: libxcb.so.1()(64bit)
Requires: libwayland-client.so.0()(64bit)
%global debug_package %{nil}
%global __os_install_post %{nil}

%description
Manage multiple TCP mappings using the bundled frpc client from the desktop.

%install
mkdir -p "%{buildroot}"
cp -a "%{stage}/usr" "%{buildroot}/"

%files
/usr/bin/frptray
/usr/lib/frptray
/usr/share/applications/io.github.acgnworld.FrpTray.desktop
/usr/share/icons/hicolor/256x256/apps/io.github.acgnworld.FrpTray.png
/usr/share/doc/frptray
/usr/share/licenses/frptray
