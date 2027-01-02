#!/usr/bin/env bash
# Install the RPM built by build-rpm.sh, check its files, start the GUI on a
# virtual display and remove it again. Meant for a disposable Fedora (or
# compatible) machine or container, run as root; it needs dnf, Xvfb and Mesa.
set -euo pipefail

cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.."
rpm=$(ls dist/proziphl-*.x86_64.rpm)
rpm -qpi "$rpm"
rpm -qpR "$rpm" | grep -F 'libarchive.so.13()(64bit)'
rpm -qpl "$rpm" | grep -Fx /usr/share/licenses/proziphl/third-party/README.txt

dnf -y install "./$rpm"
test -x /usr/bin/proziphl
test -f /usr/share/applications/proziphl.desktop
test -f /usr/share/icons/hicolor/scalable/apps/proziphl.svg
if ldd /usr/bin/proziphl | grep 'not found'; then exit 1; fi

# Smoke test: open an archive (through libarchive) and draw the window. The
# program exits by itself once the screenshot is saved.
Xvfb :99 -screen 0 1280x800x24 -nolisten tcp &
xvfb=$!
work=$(mktemp -d)
trap 'kill "$xvfb" 2>/dev/null || true; rm -rf -- "$work"' EXIT
sleep 2
python3 - "$work/sample.zip" <<'PY'
import sys, zipfile
with zipfile.ZipFile(sys.argv[1], "w", zipfile.ZIP_DEFLATED) as archive:
    archive.writestr("città.txt", "ciao")
PY
shot="$work/shot.png"
DISPLAY=:99 LANG=C timeout 120 /usr/bin/proziphl "$work/sample.zip" --screenshot "$shot"
test -s "$shot"

dnf -y remove proziphl
test ! -e /usr/bin/proziphl
test ! -e /usr/share/applications/proziphl.desktop
echo "RPM install, start and removal: OK"
