#!/usr/bin/env bash
# Build an Arch Linux package from this checkout with packaging/arch/PKGBUILD.
# The PKGBUILD normally downloads the tagged release; here its source is
# replaced by a tarball of the working tree, so CI tests the current code.
# Run as a normal user (makepkg refuses root) on Arch Linux or a derivative
# with base-devel, cargo, python and the PKGBUILD dependencies installed.
set -euo pipefail

cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.."
version=$(sed -n 's/^version = "\(.*\)"$/\1/p' Cargo.toml | head -n1)
pkgver=$(sed -n 's/^pkgver=//p' packaging/arch/PKGBUILD)
if [[ "$pkgver" != "$version" ]]; then
  echo "packaging/arch/PKGBUILD has pkgver=$pkgver but Cargo.toml has $version" >&2
  exit 1
fi

# The committed .SRCINFO (needed by the AUR) must match the PKGBUILD.
(cd packaging/arch && makepkg --printsrcinfo) | diff -u packaging/arch/.SRCINFO -

mkdir -p target/packaging dist
work=$(mktemp -d "$PWD/target/packaging/arch.XXXXXX")
trap 'rm -rf -- "$work"' EXIT
tarball="proziphl-$version.tar.gz"
tar -czf "$work/$tarball" --transform "s,^\.,proziphl-$version," \
  --exclude=./.git --exclude=./target --exclude=./dist .
sum=$(sha256sum "$work/$tarball" | cut -d' ' -f1)
sed -e "s|^source=.*|source=(\"$tarball\")|" \
    -e "s|^sha256sums=.*|sha256sums=('$sum')|" \
    packaging/arch/PKGBUILD > "$work/PKGBUILD"

dist="$PWD/dist"
(cd "$work" && PKGDEST="$dist" makepkg --cleanbuild --noconfirm)
ls -1 "dist/proziphl-$version-"*-x86_64.pkg.tar.zst
