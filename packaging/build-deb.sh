#!/usr/bin/env bash
set -euo pipefail

cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.."
export CARGO_TARGET_DIR="$PWD/target"
export CARGO_NET_OFFLINE="${CARGO_NET_OFFLINE:-true}"

target=x86_64-unknown-linux-gnu
version=$(cargo metadata --no-deps --format-version 1 | python3 -c \
  'import json, sys; print(next(p["version"] for p in json.load(sys.stdin)["packages"] if p["name"] == "proziphl"))')
artifact="$PWD/dist/proziphl_${version}_amd64.deb"

cargo build --target "$target" --release --locked
mkdir -p target/packaging dist
work=$(mktemp -d "$PWD/target/packaging/deb.XXXXXX")
trap 'rm -rf -- "$work"' EXIT
package="$work/package"

install -Dm755 "$CARGO_TARGET_DIR/$target/release/proziphl" "$package/usr/bin/proziphl"
strip --strip-unneeded "$package/usr/bin/proziphl"
install -Dm644 packaging/proziphl.desktop "$package/usr/share/applications/proziphl.desktop"
install -Dm644 packaging/proziphl.svg "$package/usr/share/icons/hicolor/scalable/apps/proziphl.svg"
install -Dm644 packaging/kde/proziphl-extract.desktop "$package/usr/share/kio/servicemenus/proziphl-extract.desktop"
install -Dm644 packaging/kde/proziphl-compress.desktop "$package/usr/share/kio/servicemenus/proziphl-compress.desktop"
install -Dm644 packaging/nemo/proziphl-extract-here.nemo_action "$package/usr/share/nemo/actions/proziphl-extract-here.nemo_action"
install -Dm644 packaging/nemo/proziphl-extract-to.nemo_action "$package/usr/share/nemo/actions/proziphl-extract-to.nemo_action"
install -Dm644 packaging/nemo/proziphl-compress.nemo_action "$package/usr/share/nemo/actions/proziphl-compress.nemo_action"
install -Dm644 packaging/nemo/proziphl-compress-zip.nemo_action "$package/usr/share/nemo/actions/proziphl-compress-zip.nemo_action"
install -Dm644 packaging/nautilus/proziphl-nautilus.py "$package/usr/share/nautilus-python/extensions/proziphl-nautilus.py"
install -Dm755 packaging/thunar/proziphl.tap "$package/usr/libexec/thunar-archive-plugin/proziphl.tap"
python3 packaging/notices.py "$target" "$package/usr/share/doc/proziphl/licenses"

mkdir -p "$package/DEBIAN"
cat > "$package/DEBIAN/control" <<CONTROL
Package: proziphl
Version: $version
Section: utils
Priority: optional
Architecture: amd64
Maintainer: ${DEB_MAINTAINER:-ProZipHL <packaging@proziphl.invalid>}
Installed-Size: $(du -sk "$package/usr" | cut -f1)
Depends: libc6 (>= 2.36), libgcc-s1, libarchive13t64 | libarchive13, libgl1, libegl1, libx11-6, libx11-xcb1, libxcursor1, libxi6, libxrandr2, libxkbcommon0, libxkbcommon-x11-0, libwayland-client0, libwayland-cursor0, libwayland-egl1, libdbus-1-3, zenity | xdg-desktop-portal-gtk | xdg-desktop-portal-kde
Suggests: python3-nautilus, thunar-archive-plugin
Description: Desktop archive manager for local files
 ProZipHL opens and extracts common archive formats and creates ZIP and 7Z
 archives. It runs locally and includes no telemetry or remote services.
CONTROL

dpkg-deb --root-owner-group --build "$package" "$work/proziphl.deb"
mv -f -- "$work/proziphl.deb" "$artifact"
printf '%s\n' "$artifact"
