#!/usr/bin/env bash
set -euo pipefail
trap 'echo "::error file=linux/packaging/build.sh,line=$LINENO::Failed: $BASH_COMMAND"' ERR
cd "$(dirname "$0")/.."
version=${1:?version required}
[[ $version =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]]
out=$PWD/target/dist/$version
mkdir -p "$out"
tmp=$(mktemp -d "$PWD/target/staging.XXXXXXXX")
trap 'rm -rf "$tmp"' EXIT
root=$tmp/root
id=io.github.acgnworld.FrpTray
archive=FrpTray-linux-x64.tar.gz
cp "target/$archive" "$out/"
tar -xzf "$out/$archive" -C "$tmp"
src=$tmp/FrpTray-linux-x64
desktop-file-validate "$src/$id.desktop"
install -Dm755 -t "$root/usr/lib/frptray" "$src/frptray" "$src/frpc"
install -d "$root/usr/bin"
ln -s ../lib/frptray/frptray "$root/usr/bin/frptray"
install -Dm644 "$src/$id.desktop" "$root/usr/share/applications/$id.desktop"
install -Dm644 "$src/frptray.png" "$root/usr/share/icons/hicolor/256x256/apps/$id.png"
install -Dm644 -t "$root/usr/share/licenses/frptray" "$src"/{LICENSE,LICENSE-frp.txt,NOTICE}
install -Dm644 "$src/README.md" "$root/usr/share/doc/frptray/README.md"

hash=$(sha256sum "$out/$archive" | cut -d' ' -f1)
sed -e "s/@VERSION@/$version/g" -e "s/@SHA256@/$hash/g" packaging/PKGBUILD.in > "$out/PKGBUILD"

mkdir "$root/DEBIAN"
cat > "$root/DEBIAN/control" <<EOF
Package: frptray
Version: $version-1
Architecture: amd64
Maintainer: FrpTray contributors <noreply@github.com>
Section: net
Priority: optional
Depends: libc6 (>= 2.35), libgcc-s1, libfontconfig1, libxkbcommon0, libx11-6, libxcb1, libwayland-client0, libsecret-tools
Homepage: https://github.com/ACGNworld/FrpTray
Description: Desktop tray manager for frp TCP tunnels
 Manage multiple TCP mappings using the bundled frpc client.
EOF
deb="$out/frptray_${version}-1_amd64.deb"
dpkg-deb -Zxz --root-owner-group --build "$root" "$deb"
dpkg-deb --info "$deb"
rpmbuild -bb --define "_topdir $tmp/rpm" --define "stage $root" \
    --define "release_version $version" packaging/frptray.spec
cp "$tmp"/rpm/RPMS/x86_64/*.rpm "$out/"
rpm -qpl "$out"/*.rpm

# A type-2 AppImage is the runtime followed by a SquashFS filesystem.
rm "$root/DEBIAN/control"
rmdir "$root/DEBIAN"
ln -s usr/bin/frptray "$root/AppRun"
cp "$src/$id.desktop" "$root/"
cp "$src/frptray.png" "$root/$id.png"
ln -s "$id.png" "$root/.DirIcon"
if [[ -n ${APPIMAGE_RUNTIME:-} ]]; then
    cp "$APPIMAGE_RUNTIME" "$tmp/runtime"
else
    curl -fsSL --retry 3 https://github.com/AppImage/type2-runtime/releases/download/continuous/runtime-x86_64 -o "$tmp/runtime"
fi
echo "617aa77314d57c8b8e4fae9c3f0b35af7b30d5529cb69e98f64f92510ed98a46  $tmp/runtime" | sha256sum -c -
cp packaging/LICENSE-AppImage "$root/usr/share/licenses/frptray/"
# The pinned static runtime supports zstd and zlib, not xz.
mksquashfs "$root" "$tmp/image" -all-root -noappend -comp zstd
image="$out/FrpTray-$version-x86_64.AppImage"
cat "$tmp/runtime" "$tmp/image" > "$image"
chmod +x "$image"
cd "$tmp"
"$image" --appimage-extract
test -x squashfs-root/AppRun
squashfs-root/usr/lib/frptray/frpc --version
