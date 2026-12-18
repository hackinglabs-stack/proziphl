#!/usr/bin/env bash
# Builds the Windows x64 installer (NSIS) and the portable ZIP into dist/.
# Runs on Linux (MinGW-w64 cross toolchain) and on Windows (MSYS2 MINGW64 shell).
set -euo pipefail

cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.."
prefix=${MINGW_PREFIX:-/usr/x86_64-w64-mingw32}
target=x86_64-pc-windows-gnu
compiler=${MAKENSIS:-makensis}
linker=${CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER:-x86_64-w64-mingw32-gcc}
pe_inspector=${MINGW_OBJDUMP:-x86_64-w64-mingw32-objdump}
resource_compiler=${MINGW_WINDRES:-x86_64-w64-mingw32-windres}

for command in "$compiler" "$linker" "$pe_inspector" "$resource_compiler" python3; do
  if ! command -v "$command" >/dev/null; then
    printf 'Strumento richiesto per Windows non trovato: %s\n' "$command" >&2
    exit 1
  fi
done
if ! rustup target list --installed | grep -Fxq "$target"; then
  printf 'Componente Rust richiesto: %s\n' "$target" >&2
  exit 1
fi
if [[ ! -f "$prefix/lib/libarchive.dll.a" || ! -d "$prefix/share/licenses" ]]; then
  printf 'Installare libarchive dinamico per MinGW-w64 con le licenze in %s.\n' "$prefix" >&2
  exit 1
fi

export CARGO_TARGET_DIR="$PWD/target"
export CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER="$linker"
native_path() {
  if command -v cygpath >/dev/null; then
    cygpath -m -- "$1"
  else
    printf '%s\n' "$1"
  fi
}
# makensis on Windows needs backslashes in File paths.
nsis_path() {
  if command -v cygpath >/dev/null; then
    cygpath -w -- "$1"
  else
    printf '%s\n' "$1"
  fi
}

version=$(cargo metadata --no-deps --format-version 1 | python3 -c \
  'import json, sys; print(next(p["version"] for p in json.load(sys.stdin)["packages"] if p["name"] == "proziphl"))')
if [[ ! $version =~ ^([0-9]+)\.([0-9]+)\.([0-9]+)$ ]]; then
  printf 'Unsupported version for Windows resources: %s\n' "$version" >&2
  exit 1
fi
numeric_version="${BASH_REMATCH[1]},${BASH_REMATCH[2]},${BASH_REMATCH[3]},0"
installer="$PWD/dist/ProZipHL-${version}-Setup-Windows11-x64.exe"
portable="$PWD/dist/ProZipHL-${version}-Portable-Windows-x64.zip"

mkdir -p target/packaging dist
work=$(mktemp -d "$PWD/target/packaging/windows.XXXXXX")
trap 'rm -rf -- "$work"' EXIT

# Icon, version information and application manifest, linked into ProZipHL.exe.
cp packaging/proziphl.ico packaging/proziphl.manifest "$work/"
cat > "$work/resources.rc" <<EOF
#include <winver.h>
1 ICON "proziphl.ico"
1 24 "proziphl.manifest"
VS_VERSION_INFO VERSIONINFO
FILEVERSION $numeric_version
PRODUCTVERSION $numeric_version
FILEOS VOS_NT_WINDOWS32
FILETYPE VFT_APP
BEGIN
  BLOCK "StringFileInfo"
  BEGIN
    BLOCK "040904B0"
    BEGIN
      VALUE "CompanyName", "Hacking Labs APS"
      VALUE "FileDescription", "ProZipHL archive manager"
      VALUE "FileVersion", "$version"
      VALUE "InternalName", "ProZipHL"
      VALUE "LegalCopyright", "MIT License - Hacking Labs APS"
      VALUE "OriginalFilename", "ProZipHL.exe"
      VALUE "ProductName", "ProZipHL"
      VALUE "ProductVersion", "$version"
    END
  END
  BLOCK "VarFileInfo"
  BEGIN
    VALUE "Translation", 0x0409, 1200
  END
END
EOF
(cd "$work" && "$resource_compiler" --input resources.rc --output-format coff --output resources.o)

export CARGO_TARGET_DIR
CARGO_TARGET_DIR=$(native_path "$CARGO_TARGET_DIR")
cargo rustc --release --locked --target "$target" -- -L "native=$(native_path "$prefix/lib")" \
  -C strip=symbols -C "link-arg=$(native_path "$work/resources.o")"

payload="$work/payload"
mkdir -p "$payload/Licenze"
install -m755 "target/$target/release/proziphl.exe" "$payload/ProZipHL.exe"
cp LICENSE "$payload/Licenze/ProZipHL-LICENSE.txt"
python3 packaging/notices.py "$target" "$(native_path "$payload/Licenze/Rust")"
cp -R -- "$prefix/share/licenses" "$payload/Licenze/MinGW"
python3 packaging/windows-dlls.py "$pe_inspector" "$(native_path "$prefix/bin")" \
  "$(native_path "$payload")" "$(native_path "$work/install.nsh")" "$(native_path "$work/remove.nsh")"

option=-D
if command -v cygpath >/dev/null; then
  export MSYS2_ARG_CONV_EXCL='*'
  option=/D
fi
"$compiler" -WX "${option}VERSION=$version" "${option}OUTPUT=$(nsis_path "$work/installer.exe")" \
  "${option}PAYLOAD=$(nsis_path "$payload")" "${option}DLL_INSTALL=$(nsis_path "$work/install.nsh")" \
  "${option}DLL_REMOVE=$(nsis_path "$work/remove.nsh")" "${option}SOURCE=$(nsis_path "$PWD")" \
  "$(nsis_path "$PWD/packaging/proziphl.nsi")"
mv -f -- "$work/installer.exe" "$installer"

# Portable ZIP: the same files as the installer, in a ProZipHL folder.
python3 - "$(native_path "$payload")" "$(native_path "$portable")" <<'EOF'
import sys
import zipfile
from pathlib import Path

payload, output = Path(sys.argv[1]), Path(sys.argv[2])
with zipfile.ZipFile(output, "w", zipfile.ZIP_DEFLATED, compresslevel=9) as archive:
    for path in sorted(payload.rglob("*")):
        if path.is_file():
            archive.write(path, Path("ProZipHL", path.relative_to(payload)).as_posix())
EOF
printf '%s\n' "$installer" "$portable"
