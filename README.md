# ProZipHL

[![CI](https://github.com/hackinglabs-stack/proziphl/actions/workflows/ci.yml/badge.svg)](https://github.com/hackinglabs-stack/proziphl/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

*Leggi in italiano: [README.it.md](README.it.md)*

ProZipHL is an open-source desktop archive manager written in Rust, built on
[egui/eframe](https://github.com/emilk/egui) and
[libarchive](https://libarchive.org/). It is developed by Hacking Labs APS.

> **WE ARE LOOKING FOR TESTERS AND DEVELOPERS!** Help us improve ProZipHL, an
> open-source archive manager written in Rust. We are looking for Linux and
> Windows users, developers and contributors willing to test the software,
> report issues and help shape its future.
> See [CONTRIBUTING.md](CONTRIBUTING.md) and the
> [good first issues](https://github.com/hackinglabs-stack/proziphl/labels/good%20first%20issue).

![ProZipHL](shots/now.png)

## Features

- **Open and browse** archives with folder navigation, filtering and selection.
- **Create** ZIP or 7Z archives from files and folders, with a selectable
  compression level and an optional AES-256 password for ZIP.
- **Extract** everything or only the selection, keeping the folder structure,
  with an optional sub-folder and a choice between *Skip* (default) and
  *Replace* for existing files.
- **Verify** an archive's integrity without writing anything to disk.
- **Modify** ZIP and 7Z archives by adding or removing entries; the original is
  replaced only after the new archive has been written successfully.
- **Preview** UTF-8 text files inside an archive (first 256 KiB).
- **Command line and Windows Explorer**: `proziphl --extract-here ARCHIVE`
  extracts into a new folder next to the archive without replacing anything,
  `proziphl --extract-to ARCHIVE` opens it with the extraction window ready
  to choose the folder, `proziphl --compress PATH...` starts a new archive
  with those items, `proziphl --compress-zip PATH...` makes a ZIP of them at
  once next to the first item (named after it, or after its folder for
  several items, with " (2)", " (3)"... added rather than replacing an
  existing file); `--destination DIR` makes the two extraction options use
  `DIR` instead of the archive's folder. The Windows installer can add *Open with*, context-menu
  (*Open*, *Extract here*, *Extract to…*) and *Send to* (*New archive*,
  *Compress to ZIP*) entries, never changing your default programs (tested in CI,
  not yet on real Windows 10/11 machines).
- **KDE Dolphin context menu** (Linux `.deb`, `.rpm` and Arch packages):
  *Actions → Extract here into a new folder (ProZipHL)* and *Extract to…
  (ProZipHL)* on a single archive, *New archive with ProZipHL* and *Compress
  to ZIP (ProZipHL)* on any selection of files and folders. Tried in Dolphin 22.12 (Plasma 5, Debian 12)
  and in Fedora 43's Dolphin (Plasma 6) on a virtual display; not yet on a
  real KDE desktop.
- **Nemo context menu** (Cinnamon, Linux Mint; same packages): *Extract here
  into a new folder (ProZipHL)* and *Extract to… (ProZipHL)* on a single
  archive, *New archive with ProZipHL* and *Compress to ZIP (ProZipHL)* on
  any selection. Tried in Nemo 5.6.4
  (Debian 12) and Nemo 6.4.5 (Fedora 43) on a virtual display, including
  names with spaces, accents, quotes and `$`; not yet on a real Cinnamon
  desktop.
- **GNOME Files (Nautilus) context menu** (same packages; needs the optional
  *nautilus-python* package: `python3-nautilus` on Debian/Ubuntu,
  `nautilus-python` on Fedora, `python-nautilus` on Arch): the same four
  entries, in English or Italian following the system language. Tried in
  Nautilus 49.6 (Fedora 43) on a virtual display, including a name with
  quotes, `$` and backticks; loaded with the older extension interfaces of
  Nautilus 42 (Ubuntu 22.04) and 43 (Debian 12) without opening Nautilus;
  not yet on a real GNOME desktop.
- **Thunar context menu** (Xfce; same packages; needs the optional
  *thunar-archive-plugin* package, and ProZipHL as the default application
  for the archive type): Thunar's own *Extract Here*, *Extract To…* and
  *Create Archive…* entries run ProZipHL. *Extract Here* uses a new folder
  named after the archive and never replaces files. Tried in Thunar 4.20.9
  with thunar-archive-plugin 0.6.0 (Fedora 43) on a virtual display: all
  three entries, with the real program extracting an archive with an
  accented name. The drag-and-drop *Extract here* entry is supported by the
  wrapper and its tests but did not appear in that test; not yet tried on a
  real Xfce desktop.

File-manager entries are not available in the AppImage and Flatpak, which
cannot add them.

ProZipHL works entirely offline: no telemetry, no remote updates, no
background services.

## Extraction safety

Each protection below is covered by automated tests (run on Linux and in CI):

- entries are never written outside the chosen folder (`../` paths, absolute
  paths, drive prefixes and Windows reserved names are skipped);
- existing symbolic links in the destination are not followed, and links or
  special files inside the archive are not extracted (also tested with hostile
  TAR archives: `../` and absolute names, a symbolic link followed by a file
  "through" it, hard links to files outside and inside the destination);
- existing files are kept unless you choose *Replace*; each file is written to
  a temporary file first and only then moved into place;
- **decompression-bomb limits**: extraction stops with an error, removing the
  partially written file, when it would write more than 1 TiB, when the bytes
  written exceed 10,000 times the archive size (checked after the first GiB),
  or when the archive has more than 1,000,000 entries. Sizes are counted on
  the data actually decompressed, not on the sizes declared in the archive.
  Files completed before the stop are kept;
- **free disk space**: extraction always leaves at least 256 MiB free on the
  destination drive. Before each file ProZipHL checks that its declared size
  fits, and while writing it re-checks the space actually left every 32 MiB
  (so a forged size or another program filling the disk is also caught).
  When the space runs out it stops with an error and removes the partially
  written file. Implemented on Linux/Unix and Windows; the Windows code path
  is compiled and tested by CI only, not yet on real Windows 10/11 machines;
- **adjustable limits**: the *Extract* window has a collapsed *Safety limits*
  section (*Limiti di sicurezza*) where the four values above can be changed
  for a trusted archive: maximum extracted size (1 GiB-64 TiB), maximum
  compression ratio (100:1-1,000,000:1), maximum number of entries
  (1,000-10,000,000) and free space to leave (0 MiB-1 TiB). Values outside
  these ranges are brought back inside them, so no choice switches a
  protection off. The values are kept until the program is closed and are
  never saved to disk; *Extract here* from the file manager always uses the
  defaults. When an extraction stops at a limit, the error message says where
  to change it.

## Format support

| Format | Browse / extract | Create | Modify | Password |
| --- | --- | --- | --- | --- |
| ZIP | Yes (tested) | Yes (tested) | Yes (tested) | AES-256 create + read (tested) |
| 7Z | Yes (tested) | Yes (tested) | Yes (tested) | Not supported |
| RAR (v4/v5) | Read only, via libarchive (not yet covered by tests) | No | No | No |
| TAR, TAR.GZ/BZ2/XZ/ZST | Via libarchive; hostile TAR archives are covered by the extraction-safety tests, ordinary listing/extraction not yet (see #5) | No | No | — |
| GZ, BZ2, XZ, ZST single streams | Yes (tested); the file is named after the archive (`notes.txt.gz` → `notes.txt`) | No | No | — |
| LZ4 single streams | Via libarchive (not yet covered by tests) | No | No | — |
| ISO 9660 (with Rock Ridge / Joliet names), CPIO (newc), AR | Yes (tested) | No | No | — |
| CAB, LZH | Via libarchive (not yet covered by tests) | No | No | — |

"Tested" means covered by the automated test suite on Linux. The test fixtures for
the read-only formats are written at run time by libarchive itself, not by
the tools that usually produce those files. Formats marked
"via libarchive" depend on the libarchive build installed on the system.
Multi-volume archives and self-extracting archives are not supported yet.

## Platform status

| Platform | Status |
| --- | --- |
| Linux x86_64 (Debian/Ubuntu family) | Builds and unit tests pass in CI (`ubuntu-latest`); a `.deb` package is built in CI. GUI not yet verified on real machines for every distribution. |
| Fedora (and RPM-based distributions) | Unit tests pass in CI in a `fedora:43` container (libarchive 3.8); an `.rpm` package is built there, installed, started once on a virtual display (Xvfb) and removed. Not yet verified on real Fedora desktops; other RPM distributions (openSUSE, RHEL clones) not tested. |
| Arch Linux | Unit tests pass in CI in an `archlinux:base-devel` container (run by `makepkg` in `check()`); a package is built there from `packaging/arch/PKGBUILD`, installed with `pacman`, started once on a virtual display (Xvfb) and removed. Not yet verified on real Arch desktops; not published in the AUR yet. Derivatives (Manjaro, EndeavourOS) not tested. |
| AppImage (x86_64, any distribution with glibc 2.35 or newer) | Built in CI in an `ubuntu:22.04` container with libarchive and its libraries bundled; in CI it is inspected and then opens a test ZIP archive and draws its window on a virtual display (Xvfb, software rendering) in `debian:12`, `fedora:43` and `archlinux:latest` containers. Not yet verified on real desktops; not signed; no built-in updates. The bundled libarchive is the Ubuntu 22.04 build (3.6.0 with Ubuntu's security fixes) and only gets fixes with a new ProZipHL AppImage. |
| Flatpak (x86_64, any distribution with Flatpak) | Built in CI in a privileged `fedora:43` container on the Freedesktop 26.08 runtime (which provides libarchive), with the test suite run inside the build sandbox; the bundle is then installed, its permissions checked (no network access), a test ZIP archive opened and the window drawn on a virtual display (Xvfb, software rendering), and it is removed. Not yet verified on real desktops; not on Flathub; not signed. |
| Other distributions | Not verified yet. Building from source should work with libarchive installed. |
| Windows 10/11 x64 | Built and tested in CI on `windows-latest` (Windows Server): tests, NSIS installer, portable ZIP, silent install, the *Open with* / context-menu / *Send to* registry entries, one start of the program, *Extract to…* and *Extract here* on a test ZIP and uninstall. **Not yet verified on real Windows 10 or 11 machines.** See [docs/install-windows.md](docs/install-windows.md). |
| macOS, Windows ARM64 | Not supported yet. |

Executables are **not code-signed**.

## Installation (Debian / Ubuntu / Pop!_OS)

Download `proziphl_1.0.1_amd64.deb` from the [Releases](../../releases) page and
install it:

```bash
sudo apt install ./proziphl_1.0.1_amd64.deb
```

## Installation (Fedora)

The `.rpm` package is built by CI and will be attached from the next release
onwards (`proziphl-<version>-1.x86_64.rpm`; release 1.0.1 has none). Install
it with:

```bash
sudo dnf install ./proziphl-<version>-1.x86_64.rpm
```

It is not signed, so `dnf` installs it as a local file without a GPG check.

## Installation (Arch Linux)

ProZipHL is not in the AUR yet. You can build and install the tagged release
with the PKGBUILD in this repository (it downloads the release source from
GitHub, checks its SHA-256 and runs the tests):

```bash
git clone https://github.com/hackinglabs-stack/proziphl.git
cd proziphl/packaging/arch
makepkg -si
```

## Installation (AppImage, any distribution)

The AppImage is built by CI and will be attached from the next release
onwards (`ProZipHL-<version>-x86_64.AppImage`; release 1.0.1 has none). It
needs no installation and no administrator rights:

```bash
chmod +x ProZipHL-<version>-x86_64.AppImage
./ProZipHL-<version>-x86_64.AppImage
```

It needs FUSE (the `fuse3` or `fuse` package with `fusermount`, present on
most desktops; `libfuse2` is not needed); without it, run it with
`--appimage-extract-and-run`. It takes OpenGL, X11/Wayland and the
C library from your system, and it does not update itself: download a new
version to update. It is not signed.

## Installation (Flatpak, any distribution)

The Flatpak bundle is built by CI and will be attached from the next release
onwards (`ProZipHL-<version>-x86_64.flatpak`; release 1.0.1 has none).
ProZipHL is not on Flathub yet. Install the bundle for your user (Flatpak
downloads the Freedesktop 26.08 runtime from Flathub if it is missing) and
start it:

```bash
flatpak install --user ./ProZipHL-<version>-x86_64.flatpak
flatpak run it.hackinglabs.ProZipHL
```

The application runs without network access (ProZipHL never needs it) and
can read and write your home folder; other locations can be opened through
the file chooser. Updates come only from installing a newer bundle. It is not
signed.

## Installation (Windows 10/11)

See the [Windows installation guide](docs/install-windows.md): installer
(`ProZipHL-<version>-Setup-Windows-x64.exe`, per-user, no administrator
rights) or portable ZIP. Neither is signed yet, so expect a SmartScreen
warning.

## Building from source

You need Rust (edition 2024, Rust 1.89 or newer) and the libarchive
development files:

```bash
sudo apt install libarchive-dev        # Debian / Ubuntu
sudo dnf install libarchive-devel      # Fedora
sudo pacman -S libarchive              # Arch Linux
cargo build --release
./target/release/proziphl
```

To build the `.deb` package (written to `dist/`):

```bash
packaging/build-deb.sh
```

To build the `.rpm` package on Fedora (needs `rpm-build` as well;
`packaging/test-rpm.sh` then installs, starts and removes it and is meant
for a disposable machine or container):

```bash
packaging/build-rpm.sh
```

To build an Arch Linux package from the current checkout instead of the
release (`makepkg` must run as a normal user; `packaging/test-arch.sh` then
installs, starts and removes it as root and is meant for a disposable machine
or container):

```bash
packaging/build-arch.sh
```

To build the AppImage (`packaging/build-appimage.sh`; meant for Ubuntu
22.04 so that the result also runs on older distributions; it downloads the
pinned `linuxdeploy`, `appimagetool` and AppImage runtime files and checks
their SHA-256; `packaging/test-appimage.sh` then inspects it and opens a test
archive with it on a virtual display):

```bash
packaging/build-appimage.sh
```

To build the Flatpak bundle (`packaging/build-flatpak.sh`; needs `flatpak`,
`flatpak-builder` and `cargo`, and installs the Freedesktop 26.08 runtime,
SDK and Rust SDK extension from Flathub if missing; the dependencies are
vendored from `Cargo.lock` first so that the build runs offline inside the
Flatpak sandbox; `packaging/test-flatpak.sh` then installs it, checks its
permissions, opens a test archive on a virtual display and removes it):

```bash
packaging/build-flatpak.sh
```

For Windows, `packaging/build-windows.sh` builds the installer and the
portable ZIP (MSYS2 or MinGW-w64, libarchive for MinGW, NSIS); see
[docs/install-windows.md](docs/install-windows.md#building-the-windows-packages-yourself).

## Contributing

Contributions are welcome! Please read [CONTRIBUTING.md](CONTRIBUTING.md), the
[Code of Conduct](CODE_OF_CONDUCT.md) and the [security policy](SECURITY.md).
The plan towards the next releases is in [ROADMAP.md](ROADMAP.md) and changes
are tracked in [CHANGELOG.md](CHANGELOG.md).

### Contributors

- Hacking Labs APS — project owner and maintainer
- [@vashisht-k](https://github.com/vashisht-k) — corrupted-archive verification test ([#11](https://github.com/hackinglabs-stack/proziphl/pull/11), [#22](https://github.com/hackinglabs-stack/proziphl/pull/22))

## License

MIT, see [LICENSE](LICENSE). Third-party licences of the bundled
dependencies are collected into the packages by `packaging/notices.py`.
