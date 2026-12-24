#!/usr/bin/env bash
# Build a Flatpak bundle (.flatpak) of ProZipHL for x86_64.
#
# Needs flatpak, flatpak-builder and cargo on the build machine, and the
# org.freedesktop.Platform/Sdk 26.08 runtimes with the rust-stable SDK
# extension from Flathub (installed by this script if missing; a privileged
# container works). cargo is only used here to vendor the dependencies,
# verified against Cargo.lock; the program is compiled inside the Flatpak SDK
# sandbox, offline, against the runtime's own libarchive.
#
# The bundle refers to Flathub for its runtime, so `flatpak install` can fetch
# the runtime when it is missing. The application itself has no network
# permission.
set -euo pipefail

cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.."
app=it.hackinglabs.ProZipHL
branch=26.08
manifest=packaging/flatpak/$app.yml
version=$(sed -n 's/^version = "\(.*\)"$/\1/p' Cargo.toml | head -n1)
artifact="$PWD/dist/ProZipHL-$version-x86_64.flatpak"
flathub=https://dl.flathub.org/repo/flathub.flatpakrepo
installation=${FLATPAK_INSTALLATION:---user}

flatpak remote-add "$installation" --if-not-exists flathub "$flathub"
flatpak install "$installation" -y --noninteractive flathub \
  "org.freedesktop.Platform//$branch" "org.freedesktop.Sdk//$branch" \
  "org.freedesktop.Sdk.Extension.rust-stable//$branch"

rm -rf target/flatpak-vendor
mkdir -p target dist
cargo vendor --locked --versioned-dirs target/flatpak-vendor > /dev/null

flatpak-builder "$installation" --force-clean --disable-rofiles-fuse \
  --state-dir=target/flatpak-builder --repo=target/flatpak-repo \
  target/flatpak-build "$manifest"
flatpak build-bundle --runtime-repo="$flathub" \
  target/flatpak-repo "$artifact" "$app" master
printf '%s\n' "$artifact"
