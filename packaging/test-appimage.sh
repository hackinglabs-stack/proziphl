#!/usr/bin/env bash
# Check the AppImage built by build-appimage.sh: inspect its contents, then
# open a small ZIP archive with it on a virtual display and save a screenshot
# of the window. Meant for a disposable Linux machine or container with Xvfb,
# Mesa, python3 and the usual desktop libraries (OpenGL/EGL, X11, xkbcommon),
# which an AppImage takes from the host. No FUSE is needed: the AppImage is
# run extracted. Pass a directory as the first argument to keep the screenshot.
set -euo pipefail

cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.."
appimage=$(ls "$PWD"/dist/ProZipHL-*-x86_64.AppImage)
keep=${1:-}
work=$(mktemp -d)
cleanup() {
  [[ -n "${xvfb:-}" ]] && kill "$xvfb" 2>/dev/null || true
  rm -rf -- "$work"
}
trap cleanup EXIT

# Contents: the program, its desktop entry and icon, the licences, libarchive
# bundled, and none of the base system libraries that must come from the host.
(cd "$work" && "$appimage" --appimage-extract > /dev/null)
root="$work/squashfs-root"
test -x "$root/AppRun"
test -x "$root/usr/bin/proziphl"
test -f "$root/proziphl.desktop"
test -f "$root/usr/share/doc/proziphl/LICENSE"
test -f "$root/usr/share/doc/proziphl/licenses/README.txt"
test -f "$root/usr/share/doc/proziphl/bundled-libraries/README.txt"
compgen -G "$root/usr/lib/libarchive.so.13*" > /dev/null
for forbidden in libc.so libGL libEGL libX11 libwayland libxkbcommon libgcc_s; do
  if compgen -G "$root/usr/lib/$forbidden*" > /dev/null; then
    echo "Base system library bundled: $forbidden" >&2
    exit 1
  fi
done
ldd "$root/usr/bin/proziphl" | tee "$work/ldd.txt"
if grep 'not found' "$work/ldd.txt"; then exit 1; fi
grep -F "libarchive.so.13 => $root/" "$work/ldd.txt"

# Smoke test: open an archive (through the bundled libarchive) and draw the
# window. The program exits by itself once the screenshot is saved.
python3 - "$work/sample.zip" <<'PY'
import sys, zipfile
with zipfile.ZipFile(sys.argv[1], "w", zipfile.ZIP_DEFLATED) as archive:
    archive.writestr("documenti/leggimi.txt", "ProZipHL AppImage test\n" * 100)
    archive.writestr("documenti/èàù.txt", "accented name\n")
PY
Xvfb :99 -screen 0 1280x800x24 -nolisten tcp &
xvfb=$!
sleep 2
shot="$work/proziphl-appimage.png"
DISPLAY=:99 LIBGL_ALWAYS_SOFTWARE=1 APPIMAGE_EXTRACT_AND_RUN=1 \
  timeout 120 "$appimage" "$work/sample.zip" --screenshot "$shot"
size=$(stat -c %s "$shot")
if (( size < 1000 )); then
  echo "Screenshot is empty ($size bytes)" >&2
  exit 1
fi
if [[ -n "$keep" ]]; then
  mkdir -p "$keep"
  cp -- "$shot" "$keep/"
fi
echo "AppImage contents, archive opening and start-up: OK"
