#!/usr/bin/env bash
# Install the package built by build-arch.sh, check its files, start the GUI
# on a virtual display and remove it again. Meant for a disposable Arch Linux
# machine or container, run as root; it needs pacman, Xvfb and Mesa.
set -euo pipefail

cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.."
pkg=$(ls dist/proziphl-[0-9]*-x86_64.pkg.tar.zst)
pacman -Qip "$pkg"
pacman -Qip "$pkg" | grep -E '^Depends On .*libarchive'
pacman -Qlp "$pkg" | grep -F /usr/share/licenses/proziphl/third-party/README.txt

pacman -U --noconfirm "$pkg"
test -x /usr/bin/proziphl
test -f /usr/share/applications/proziphl.desktop
test -f /usr/share/icons/hicolor/scalable/apps/proziphl.svg
test -f /usr/share/licenses/proziphl/LICENSE
test -f /usr/share/kio/servicemenus/proziphl-extract.desktop
test -f /usr/share/kio/servicemenus/proziphl-compress.desktop
test -f /usr/share/nemo/actions/proziphl-extract-here.nemo_action
test -f /usr/share/nemo/actions/proziphl-extract-to.nemo_action
test -f /usr/share/nemo/actions/proziphl-compress.nemo_action
test -f /usr/share/nemo/actions/proziphl-compress-zip.nemo_action
test -f /usr/share/nautilus-python/extensions/proziphl-nautilus.py
test -x /usr/lib/xfce4/thunar-archive-plugin/proziphl.tap
if ldd /usr/bin/proziphl | grep 'not found'; then exit 1; fi

# Smoke test: the window must open and the program must keep running.
Xvfb :99 -screen 0 1280x800x24 -nolisten tcp &
xvfb=$!
trap 'kill "$xvfb" 2>/dev/null || true' EXIT
sleep 2
DISPLAY=:99 /usr/bin/proziphl &
app=$!
sleep 5
if ! kill -0 "$app" 2>/dev/null; then
  wait "$app" || true
  echo "ProZipHL exited during start-up" >&2
  exit 1
fi
kill "$app"
wait "$app" || true

pacman -Rns --noconfirm proziphl
test ! -e /usr/bin/proziphl
test ! -e /usr/share/applications/proziphl.desktop
test ! -e /usr/share/kio/servicemenus/proziphl-extract.desktop
test ! -e /usr/share/nemo/actions/proziphl-compress.nemo_action
test ! -e /usr/share/nemo/actions/proziphl-compress-zip.nemo_action
test ! -e /usr/share/nautilus-python/extensions/proziphl-nautilus.py
test ! -e /usr/lib/xfce4/thunar-archive-plugin/proziphl.tap
echo "Arch package install, start and removal: OK"
