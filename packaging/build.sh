#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
export RUSTFLAGS="--remap-path-prefix=$PWD=/build/randomcartoons --remap-path-prefix=$HOME=/build/user"
bash packaging/linux.sh
cargo build --locked --release --target x86_64-pc-windows-gnu
python3 packaging/notices.py
out=dist/v0.2.1-preview
base=BRT-RandomCartoons-v0.2.1-preview
linux=$base-linux-x86_64
windows=$base-windows-x86_64
mkdir -p "$out"
stage=$(mktemp -d)
trap 'rm -rf -- "$stage"' EXIT
name=brt-randomcartoons
win=target/x86_64-pc-windows-gnu/release/$name.exe
cp "$win" "$out/$windows.exe"
cp "target/release/$name" "$out/$linux"
mkdir -p "$stage/portable"
cp -r "$win" README.md LICENSE CHANGELOG.md THIRD_PARTY_NOTICES.md target/legal "$stage/portable/"
mkdir "$stage/portable/docs"
cp docs/{ARCHITECTURE,BUILD,DEPENDENCIES,MIGRATION,WINDOWS-VALIDATION}.md "$stage/portable/docs/"
touch "$stage/portable/portable.flag"
cp -r docs/screenshots "$stage/portable/docs/"
root=$PWD
(cd "$stage/portable" && zip -qr "$stage/portable.zip" .)
mv "$stage/portable.zip" "$root/$out/$windows-portable.zip"
python3 - <<'PY'
from pathlib import Path
with open("target/uninstall.nsh","w") as out:
    for p in sorted(Path("target/legal").rglob("*"),reverse=True):
        op="RMDir" if p.is_dir() else "Delete"
        print(op+' "$INSTDIR\\'+str(p.relative_to("target")).replace("/","\\")+'"',file=out)
    print('RMDir "$INSTDIR\\legal"',file=out)
PY
makensis -V2 packaging/windows.nsi
desktop-file-validate "packaging/$name.desktop"
deb=$stage/deb
install -Dm755 "$out/$linux" "$deb/usr/bin/$name"
install -Dm644 "packaging/$name.desktop" "$deb/usr/share/applications/$name.desktop"
install -Dm644 "packaging/$name.svg" "$deb/usr/share/icons/hicolor/scalable/apps/$name.svg"
doc="$deb/usr/share/doc/$name"
mkdir -p "$doc" "$deb/DEBIAN"
cp -r target/legal README.md LICENSE THIRD_PARTY_NOTICES.md CHANGELOG.md "$stage/portable/docs" "$doc/"
cat LICENSE THIRD_PARTY_NOTICES.md >"$doc/copyright"
glibc=$(objdump -T "$out/$linux" | grep -oE 'GLIBC_[0-9.]+' | sort -Vu | tail -1)
cat >"$deb/DEBIAN/control" <<CONTROL
Package: $name
Version: 0.2.1~preview
Architecture: amd64
Maintainer: BRT RandomCartoons contributors <noreply@users.noreply.github.com>
Section: video
Priority: optional
Depends: libc6 (>= ${glibc#GLIBC_}), libgcc-s1, libgl1, libegl1, libxkbcommon0, libx11-6, libxcursor1, libxi6, libxrandr2, libwayland-client0
Recommends: adb, ffmpeg, kdialog | zenity
Description: Select and send random video batches to Android
 Native desktop application with cycle history and metadata checks.
CONTROL
dpkg-deb --root-owner-group --build "$deb" "$out/$linux.deb"
(cd target && zip -qr "$stage/licenses.zip" legal)
mv "$stage/licenses.zip" "$out/$base-licenses.zip"
(cd "$out" && sha256sum "$linux" "$linux.deb" "$windows.exe" "$windows-portable.zip" "$windows-setup.exe" "$base-licenses.zip" >SHA256SUMS)
