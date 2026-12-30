#!/bin/sh
set -eu
archive=${1:?请提供官方 frp_0.72.1_linux_amd64.tar.gz 路径}
test "$(uname -m)" = x86_64 || { echo "仅支持 x86_64 构建" >&2; exit 1; }
hash=2cd1ea94ad059d457d52a74a5346fa7807ed196187405e834f5547df20ee4394
printf '%s  %s\n' "$hash" "$archive" | sha256sum -c -
cargo build --release --locked --target-dir target
name=FrpTray-linux-x64
tmp=$(mktemp -d target/package.XXXXXXXX)
trap 'rm -rf "$tmp"' EXIT
mkdir "$tmp/$name"
tar -xzf "$archive" -C "$tmp/$name" --strip-components=1 frp_0.72.1_linux_amd64/frpc
cp target/release/frptray install.sh frptray.png io.github.acgnworld.FrpTray.desktop README.md ../LICENSE ../LICENSE-frp.txt ../NOTICE "$tmp/$name/"
tar -czf "target/$name.tar.gz" -C "$tmp" "$name"
