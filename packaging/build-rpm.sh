#!/usr/bin/env bash
# Build an x86_64 RPM (Fedora and compatible distributions) from this checkout.
# Requirements: cargo, gcc, libarchive-devel, python3 and rpm-build.
set -euo pipefail

cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.."
export CARGO_TARGET_DIR="$PWD/target"
export CARGO_NET_OFFLINE="${CARGO_NET_OFFLINE:-true}"

target=x86_64-unknown-linux-gnu
version=$(cargo metadata --no-deps --format-version 1 | python3 -c \
  'import json, sys; print(next(p["version"] for p in json.load(sys.stdin)["packages"] if p["name"] == "proziphl"))')
release="${RPM_RELEASE:-1}"

cargo build --target "$target" --release --locked
mkdir -p target/packaging dist
work=$(mktemp -d "$PWD/target/packaging/rpm.XXXXXX")
trap 'rm -rf -- "$work"' EXIT
stage="$work/stage"

install -Dm755 "$CARGO_TARGET_DIR/$target/release/proziphl" "$stage/usr/bin/proziphl"
strip --strip-unneeded "$stage/usr/bin/proziphl"
install -Dm644 packaging/proziphl.desktop "$stage/usr/share/applications/proziphl.desktop"
install -Dm644 packaging/proziphl.svg "$stage/usr/share/icons/hicolor/scalable/apps/proziphl.svg"
install -Dm644 packaging/kde/proziphl-extract.desktop "$stage/usr/share/kio/servicemenus/proziphl-extract.desktop"
install -Dm644 packaging/kde/proziphl-compress.desktop "$stage/usr/share/kio/servicemenus/proziphl-compress.desktop"
install -Dm644 packaging/nemo/proziphl-extract-here.nemo_action "$stage/usr/share/nemo/actions/proziphl-extract-here.nemo_action"
install -Dm644 packaging/nemo/proziphl-extract-to.nemo_action "$stage/usr/share/nemo/actions/proziphl-extract-to.nemo_action"
install -Dm644 packaging/nemo/proziphl-compress.nemo_action "$stage/usr/share/nemo/actions/proziphl-compress.nemo_action"
install -Dm644 packaging/nemo/proziphl-compress-zip.nemo_action "$stage/usr/share/nemo/actions/proziphl-compress-zip.nemo_action"
install -Dm644 packaging/nautilus/proziphl-nautilus.py "$stage/usr/share/nautilus-python/extensions/proziphl-nautilus.py"
install -Dm755 packaging/thunar/proziphl.tap "$stage/usr/libexec/thunar-archive-plugin/proziphl.tap"
install -Dm644 LICENSE "$stage/usr/share/licenses/proziphl/LICENSE"
python3 packaging/notices.py "$target" "$stage/usr/share/licenses/proziphl/third-party"

# rpmbuild finds the libraries the binary links (libarchive, glibc, ...) by
# itself. The windowing, OpenGL and D-Bus libraries are loaded at run time
# with dlopen, so they are listed explicitly by soname, which works on any RPM
# distribution regardless of how it names its packages.
cat > "$work/proziphl.spec" <<SPEC
%global debug_package %{nil}
%global __strip /bin/true

Name:           proziphl
Version:        $version
Release:        $release
Summary:        Desktop archive manager for local files
License:        MIT
URL:            https://github.com/hackinglabs-stack/proziphl
ExclusiveArch:  x86_64
Requires:       libGL.so.1()(64bit)
Requires:       libEGL.so.1()(64bit)
Requires:       libX11.so.6()(64bit)
Requires:       libX11-xcb.so.1()(64bit)
Requires:       libXcursor.so.1()(64bit)
Requires:       libXi.so.6()(64bit)
Requires:       libXrandr.so.2()(64bit)
Requires:       libxkbcommon.so.0()(64bit)
Requires:       libxkbcommon-x11.so.0()(64bit)
Requires:       libwayland-client.so.0()(64bit)
Requires:       libwayland-cursor.so.0()(64bit)
Requires:       libwayland-egl.so.1()(64bit)
Requires:       libdbus-1.so.3()(64bit)
Requires:       (zenity or xdg-desktop-portal-gtk or xdg-desktop-portal-kde or xdg-desktop-portal-gnome)
Suggests:       nautilus-python
Suggests:       thunar-archive-plugin

%description
ProZipHL opens and extracts common archive formats and creates ZIP and 7Z
archives. It runs locally and includes no telemetry or remote services.

%install
cp -a "$stage/." %{buildroot}/

%files
%license /usr/share/licenses/proziphl
/usr/bin/proziphl
/usr/share/applications/proziphl.desktop
/usr/share/icons/hicolor/scalable/apps/proziphl.svg
/usr/share/kio/servicemenus/proziphl-extract.desktop
/usr/share/kio/servicemenus/proziphl-compress.desktop
/usr/share/nemo/actions/proziphl-extract-here.nemo_action
/usr/share/nemo/actions/proziphl-extract-to.nemo_action
/usr/share/nemo/actions/proziphl-compress.nemo_action
/usr/share/nemo/actions/proziphl-compress-zip.nemo_action
/usr/share/nautilus-python/extensions/proziphl-nautilus.py
/usr/libexec/thunar-archive-plugin/proziphl.tap

%changelog
* $(LC_ALL=C date -u +'%a %b %d %Y') ProZipHL maintainers - $version-$release
- Binary package built from the upstream sources; see CHANGELOG.md.
SPEC

rpmbuild -bb --quiet \
  --define "_topdir $work/rpmbuild" \
  --define "_rpmdir $work/out" \
  --define "_build_name_fmt %%{NAME}-%%{VERSION}-%%{RELEASE}.%%{ARCH}.rpm" \
  "$work/proziphl.spec"
artifact="$PWD/dist/proziphl-${version}-${release}.x86_64.rpm"
mv -f -- "$work/out/proziphl-${version}-${release}.x86_64.rpm" "$artifact"
printf '%s\n' "$artifact"
