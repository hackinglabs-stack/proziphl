#!/usr/bin/env bash
# Build a portable x86_64 AppImage of ProZipHL.
#
# Meant for Ubuntu 22.04 (glibc 2.35), so that the AppImage also starts on
# older distributions; CI runs it in an ubuntu:22.04 container. It needs
# cargo, gcc, libarchive-dev, python3, file, curl and the copyright files of
# the Debian packages it bundles (dpkg).
#
# libarchive and the libraries it needs are bundled by linuxdeploy. The base
# system libraries (glibc, OpenGL/EGL, X11, Wayland, ...) are deliberately not
# bundled: they must come from the host, as on every AppImage.
#
# The packaging tools are pinned release files checked against SHA-256 sums.
# They are only used to build the package: the AppImage itself contains no
# updater and makes no network connections. Set APPIMAGE_TOOLS to a directory
# that already holds the three files to build without downloading them.
set -euo pipefail

cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.."
export CARGO_TARGET_DIR="$PWD/target"
export CARGO_NET_OFFLINE="${CARGO_NET_OFFLINE:-true}"
# Containers usually have no FUSE: run the tools' AppImages extracted.
export APPIMAGE_EXTRACT_AND_RUN=1
export NO_CLEANUP=1

target=x86_64-unknown-linux-gnu
version=$(sed -n 's/^version = "\(.*\)"$/\1/p' Cargo.toml | head -n1)
artifact="$PWD/dist/ProZipHL-$version-x86_64.AppImage"

linuxdeploy_url=https://github.com/linuxdeploy/linuxdeploy/releases/download/1-alpha-20251107-1/linuxdeploy-x86_64.AppImage
linuxdeploy_sha=c20cd71e3a4e3b80c3483cef793cda3f4e990aca14014d23c544ca3ce1270b4d
appimagetool_url=https://github.com/AppImage/appimagetool/releases/download/1.9.1/appimagetool-x86_64.AppImage
appimagetool_sha=ed4ce84f0d9caff66f50bcca6ff6f35aae54ce8135408b3fa33abfc3cb384eb0
runtime_url=https://github.com/AppImage/type2-runtime/releases/download/20251108/runtime-x86_64
runtime_sha=2fca8b443c92510f1483a883f60061ad09b46b978b2631c807cd873a47ec260d

tools="${APPIMAGE_TOOLS:-$PWD/target/packaging/appimage-tools}"
mkdir -p "$tools" target/packaging dist
fetch() {
  local url=$1 sha=$2 file="$tools/${1##*/}"
  if [[ ! -f "$file" ]]; then
    curl -fsSL --retry 3 -o "$file.part" "$url"
    mv -f -- "$file.part" "$file"
  fi
  if ! printf '%s  %s\n' "$sha" "$file" | sha256sum --check --quiet; then
    echo "Checksum mismatch for $file" >&2
    exit 1
  fi
  chmod +x "$file"
}
fetch "$linuxdeploy_url" "$linuxdeploy_sha"
fetch "$appimagetool_url" "$appimagetool_sha"
fetch "$runtime_url" "$runtime_sha"

cargo build --target "$target" --release --locked

work=$(mktemp -d "$PWD/target/packaging/appimage.XXXXXX")
trap 'rm -rf -- "$work"' EXIT
appdir="$work/ProZipHL.AppDir"

install -Dm755 "$CARGO_TARGET_DIR/$target/release/proziphl" "$appdir/usr/bin/proziphl"
strip --strip-unneeded "$appdir/usr/bin/proziphl"
install -Dm644 packaging/proziphl.svg "$appdir/usr/share/icons/hicolor/scalable/apps/proziphl.svg"
install -Dm644 packaging/proziphl-256.png "$appdir/usr/share/icons/hicolor/256x256/apps/proziphl.png"
doc="$appdir/usr/share/doc/proziphl"
install -Dm644 LICENSE "$doc/LICENSE"
python3 packaging/notices.py "$target" "$doc/licenses"

(cd "$work" && "$tools/linuxdeploy-x86_64.AppImage" \
  --appdir "$appdir" \
  --executable "$appdir/usr/bin/proziphl" \
  --desktop-file "$OLDPWD/packaging/proziphl.desktop")

# Attribution for every bundled system library (from its Debian package).
bundled="$doc/bundled-libraries"
mkdir -p "$bundled"
summary="$bundled/README.txt"
{
  echo 'Librerie di sistema incluse / Bundled system libraries'
  echo
  echo 'Unmodified binaries from Ubuntu 22.04 packages. Their licence and'
  echo 'copyright files are in the folders below; the corresponding source code'
  echo 'is the listed Ubuntu source package and version, published at'
  echo 'https://launchpad.net/ubuntu/+source/<source-package>/<version>.'
  echo
} > "$summary"
for lib in "$appdir"/usr/lib/*.so*; do
  name=${lib##*/}
  path=$(ldconfig -p | awk -v n="$name" '$1 == n { print $NF; exit }')
  pkg=$(dpkg -S "${path:-/nonexistent}" 2>/dev/null | head -n1 | cut -d: -f1 || true)
  if [[ -z "$pkg" ]]; then
    pkg=$(dpkg -S "*/$name" 2>/dev/null | head -n1 | cut -d: -f1 || true)
  fi
  if [[ -z "$pkg" || ! -f "/usr/share/doc/$pkg/copyright" ]]; then
    echo "No Debian copyright file found for bundled $name" >&2
    exit 1
  fi
  printf '%s — %s (source: %s %s)\n' "$name" "$pkg" \
    "$(dpkg-query -W -f '${source:Package}' "$pkg")" \
    "$(dpkg-query -W -f '${source:Version}' "$pkg")" >> "$summary"
  install -Dm644 "/usr/share/doc/$pkg/copyright" "$bundled/$pkg/copyright"
done

# Never ship the host's graphics or C libraries.
for forbidden in libc.so libGL libEGL libX11 libwayland libxkbcommon libgcc_s; do
  if compgen -G "$appdir/usr/lib/$forbidden*" > /dev/null; then
    echo "Base system library bundled by mistake: $forbidden" >&2
    exit 1
  fi
done

ARCH=x86_64 "$tools/appimagetool-x86_64.AppImage" --no-appstream \
  --runtime-file "$tools/runtime-x86_64" "$appdir" "$work/ProZipHL.AppImage"
mv -f -- "$work/ProZipHL.AppImage" "$artifact"
printf '%s\n' "$artifact"
