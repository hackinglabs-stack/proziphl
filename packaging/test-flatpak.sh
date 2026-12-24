#!/usr/bin/env bash
# Check the Flatpak bundle built by build-flatpak.sh: install it, check its
# permissions (no network) and contents, open a small ZIP archive with it on
# a virtual display and save a screenshot of the window, then uninstall it.
# Meant for a disposable machine or container with flatpak, Xvfb and python3;
# the runtime comes from Flathub. Pass a directory as the first argument to
# keep the screenshot.
set -euo pipefail

cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.."
app=it.hackinglabs.ProZipHL
bundle=$(ls "$PWD"/dist/ProZipHL-*-x86_64.flatpak)
installation=${FLATPAK_INSTALLATION:---user}
keep=${1:-}
# The application may only see the home folder, so work there.
work=$(mktemp -d "$HOME/proziphl-flatpak-test.XXXXXX")
cleanup() {
  [[ -n "${xvfb:-}" ]] && kill "$xvfb" 2>/dev/null || true
  rm -rf -- "$work"
}
trap cleanup EXIT

flatpak remote-add "$installation" --if-not-exists flathub \
  https://dl.flathub.org/repo/flathub.flatpakrepo
flatpak install "$installation" -y --noninteractive "$bundle"
flatpak info "$installation" "$app"

# Permissions: offline by construction, and nothing beyond what the manifest
# documents.
flatpak info "$installation" --show-permissions "$app" | tee "$work/permissions.txt"
if grep -E '^shared=.*network' "$work/permissions.txt"; then
  echo "The Flatpak must not have network access" >&2
  exit 1
fi
grep -E '^filesystems=home;$' "$work/permissions.txt"

# Contents: program, desktop entry with the matching icon, licences.
files=$(flatpak info "$installation" --show-location "$app")/files
test -x "$files/bin/proziphl"
desktop="$files/share/applications/$app.desktop"
grep -qx "Icon=$app" "$desktop"
grep -qx 'StartupWMClass=proziphl' "$desktop"
test -f "$files/share/icons/hicolor/scalable/apps/$app.svg"
test -f "$files/share/icons/hicolor/256x256/apps/$app.png"
test -f "$files/share/doc/proziphl/LICENSE"
test -f "$files/share/doc/proziphl/licenses/README.txt"

# Smoke test: open an archive (through the runtime's libarchive) and draw the
# window. The program exits by itself once the screenshot is saved.
python3 - "$work/sample.zip" <<'PY'
import sys, zipfile
with zipfile.ZipFile(sys.argv[1], "w", zipfile.ZIP_DEFLATED) as archive:
    archive.writestr("documenti/leggimi.txt", "ProZipHL Flatpak test\n" * 100)
    archive.writestr("documenti/èàù.txt", "accented name\n")
PY
Xvfb :98 -screen 0 1280x800x24 -nolisten tcp &
xvfb=$!
sleep 2
shot="$work/proziphl-flatpak.png"
DISPLAY=:98 timeout 180 flatpak run "$installation" --env=LIBGL_ALWAYS_SOFTWARE=1 \
  "$app" "$work/sample.zip" --screenshot "$shot"
size=$(stat -c %s "$shot")
if (( size < 1000 )); then
  echo "Screenshot is empty ($size bytes)" >&2
  exit 1
fi
if [[ -n "$keep" ]]; then
  mkdir -p "$keep"
  cp -- "$shot" "$keep/"
fi

flatpak uninstall "$installation" -y --noninteractive "$app"
if flatpak info "$installation" "$app" > /dev/null 2>&1; then
  echo "The application is still installed" >&2
  exit 1
fi
echo "Flatpak install, permissions, contents, archive opening, start and removal: OK"
