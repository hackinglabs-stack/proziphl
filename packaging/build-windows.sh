#!/usr/bin/env bash
set -euo pipefail

cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.."
prefix=${MINGW_PREFIX:-/usr/x86_64-w64-mingw32}
target=x86_64-pc-windows-gnu
compiler=${MAKENSIS:-makensis}
linker=${CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER:-x86_64-w64-mingw32-gcc}
pe_inspector=${MINGW_OBJDUMP:-x86_64-w64-mingw32-objdump}

for command in "$compiler" "$linker" "$pe_inspector" python3; do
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

version=$(cargo metadata --no-deps --format-version 1 | python3 -c \
  'import json, sys; print(next(p["version"] for p in json.load(sys.stdin)["packages"] if p["name"] == "proziphl"))')
artifact="$PWD/dist/ProZipHL-${version}-Setup-Windows11-x64.exe"
export CARGO_TARGET_DIR
CARGO_TARGET_DIR=$(native_path "$CARGO_TARGET_DIR")
cargo rustc --release --locked --target "$target" -- -L "native=$(native_path "$prefix/lib")"

mkdir -p target/packaging dist
work=$(mktemp -d "$PWD/target/packaging/windows.XXXXXX")
trap 'rm -rf -- "$work"' EXIT
payload="$work/payload"
mkdir -p "$payload/Licenze"
install -m755 "target/$target/release/proziphl.exe" "$payload/ProZipHL.exe"
python3 packaging/notices.py "$target" "$(native_path "$payload/Licenze/Rust")"
cp -R -- "$prefix/share/licenses" "$payload/Licenze/MinGW"
python3 packaging/windows-dlls.py "$pe_inspector" "$(native_path "$prefix/bin")" \
  "$(native_path "$payload")" "$(native_path "$work/install.nsh")" "$(native_path "$work/remove.nsh")"

option=-D
if command -v cygpath >/dev/null; then
  export MSYS2_ARG_CONV_EXCL='*'
  option=/D
fi
"$compiler" "${option}VERSION=$version" "${option}OUTPUT=$(native_path "$work/setup.exe")" \
  "${option}PAYLOAD=$(native_path "$payload")" "${option}DLL_INSTALL=$(native_path "$work/install.nsh")" \
  "${option}DLL_REMOVE=$(native_path "$work/remove.nsh")" "$(native_path "$PWD/packaging/proziphl.nsi")"
mv -f -- "$work/setup.exe" "$artifact"
printf '%s\n' "$artifact"
