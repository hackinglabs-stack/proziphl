# Changelog

All notable changes to this project are documented in this file.
The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/)
and the project follows [Semantic Versioning](https://semver.org/).

## [Unreleased]

### Added

- *Safety limits* section (*Limiti di sicurezza*, collapsed by default) in
  the *Extract* window: the maximum extracted size, maximum compression
  ratio, maximum number of entries and free-space reserve can be changed for
  a trusted archive. Every value is bounded (1 GiB-64 TiB, 100:1-1,000,000:1,
  1,000-10,000,000 entries, 0 MiB-1 TiB) so no choice turns a protection off;
  the values last until the program is closed and are never written to disk.
  An extraction stopped by a limit now says where to change it. New tests
  cover the bounds, the values kept for the next extraction and the message.

### Fixed

- ZIP archives created or modified on Windows stored entry names in the
  Windows ANSI code page without the ZIP UTF-8 flag, so other programs (and
  .NET's `ZipFile`) showed accented names such as `città.txt` garbled;
  ProZipHL itself read them back correctly, which is why its own tests did
  not notice. The ZIP writer now always stores UTF-8 names with the UTF-8
  flag (`hdrcharset=UTF-8`). Found by the new Windows CI check of *Compress
  to ZIP*; a new test checks the raw name bytes and the flag (it fails only
  on Windows without the fix, since Linux already used UTF-8). Archives
  made by version 1.0.1 on Windows keep their old names.

### Added

- One-click *Compress to ZIP*: the new `--compress-zip PATH...` option
  creates a ZIP archive of the given files and folders at once, in the folder
  of the first item, named after it (a file without its extension, or a
  folder) or, for several items, after that folder; when the name is taken
  (by a file, a folder or even a dangling link), " (2)", " (3)"... is added,
  so nothing is ever replaced. The new archive is then shown. Entries added
  to KDE Dolphin (*Compress to ZIP (ProZipHL)* in the existing service menu),
  Nemo (a new `proziphl-compress-zip.nemo_action`, installed by the `.deb`,
  `.rpm` and Arch packages), Nautilus (a fourth extension entry) and the
  Windows installer (a second *Send to* shortcut, removed on update and
  uninstall). Tests: naming rules and taken names, the interface job
  (existing archive left untouched, unreadable selection creates nothing),
  command line, KDE/Nemo/Nautilus entries; the Windows CI job checks the
  shortcut and runs `--compress-zip` next to an existing archive. The
  program itself was run with `--compress-zip` under Xvfb; the new menu
  entries have not yet been clicked inside Dolphin, Nemo or Nautilus.
- Thunar (Xfce) support through thunar-archive-plugin: a
  `packaging/thunar/proziphl.tap` wrapper installed by the `.deb` and `.rpm`
  (`/usr/libexec/thunar-archive-plugin/`, plug-in suggested) and the Arch
  package (`/usr/lib/xfce4/thunar-archive-plugin/`, optional dependency).
  When ProZipHL is the default application for an archive type, Thunar's
  *Extract Here*, *Extract To…* and *Create Archive…* entries (and the
  drag-and-drop *Extract here*) run ProZipHL, one window per archive. A unit
  test runs the wrapper with a stand-in `proziphl` and checks the exact
  command lines (accents, quotes, `$`, backticks, a name containing
  `--compress`, several archives); the `.deb` and Arch CI jobs check that
  it is installed and removed. Tried by hand in Thunar 4.20.9 with
  thunar-archive-plugin 0.6.0 (`fedora:43` container) under Xvfb with the
  real program: *Extract Here* extracted an accented ZIP into a new folder,
  *Extract To…* opened the extraction window on the archive's folder,
  *Create Archive…* opened *New archive* with the selected file. The
  drag-and-drop entry did not appear in that test, so it is covered only by
  the unit test. Not yet on a real Xfce desktop.
- `--destination DIR` command-line option for `--extract-here` (extract into
  a new folder inside `DIR` instead of next to the archive) and
  `--extract-to` (suggest `DIR` in the extraction window).
- GNOME Files (Nautilus) context-menu entries in the `.deb`, `.rpm` and Arch
  packages: a nautilus-python extension
  (`/usr/share/nautilus-python/extensions/proziphl-nautilus.py`, active when
  the optional nautilus-python package is installed; suggested by the `.deb`
  and `.rpm`, an optional dependency of the Arch package) with *Extract here
  into a new folder (ProZipHL)* and *Extract to… (ProZipHL)* for a single
  local archive of the types listed in the desktop entry and *New archive
  with ProZipHL* for any selection of local items, labelled in English or
  Italian after the system language. It starts `proziphl` with an argument
  list (no shell). Supports the Nautilus 4.1, 4.0 and 3.0 extension
  interfaces. `packaging/test-nautilus.py` (run by the Linux CI job) checks
  the entries, labels and exact argument lists against stand-in modules;
  the `.deb` and Arch CI jobs check that the file is installed and removed.
  Tried by hand in Nautilus 49.6 (`fedora:43` container) under Xvfb with a
  stand-in program that recorded the arguments: the extraction entries
  appear only on an archive, all three pass the exact paths (accents,
  spaces, quotes, `$`, backticks, two selected items); with the real
  program, *Extract here* extracted the archive into a new folder. Loaded
  with the real
  Nautilus 3.0 (Ubuntu 22.04, Nautilus 42) and 4.0 (Debian 12, Nautilus 43)
  interfaces without opening Nautilus. Not yet on a real GNOME desktop.
- Nemo actions (Cinnamon, Linux Mint) in the `.deb`, `.rpm` and Arch
  packages (`/usr/share/nemo/actions/`): *Extract here into a new folder
  (ProZipHL)* and *Extract to… (ProZipHL)* for a single archive of the types
  listed in the desktop entry, and *New archive with ProZipHL* for any
  selection of local files and folders. They run the existing
  `--extract-here`, `--extract-to` and `--compress` options and are hidden
  if `proziphl` is not installed. A unit test expands each action's command
  line the way Nemo does (with and without Nemo 5.6+'s escaping) and runs it
  through the parser, including a name with a quote, `$`, backticks and a
  backslash; the `.deb` and Arch CI jobs check that the files are installed
  and removed. Tried by hand in Nemo 5.6.4 (`debian:12` container) and Nemo
  6.4.5 (`fedora:43` container) under Xvfb with a stand-in program that
  recorded the arguments: the extraction entries appear only on the archive,
  and all three entries pass the exact paths (accents, spaces, quotes, `$`,
  backticks, four selected items). Not yet on a real Cinnamon desktop.
- KDE Dolphin service menus in the `.deb`, `.rpm` and Arch packages
  (`/usr/share/kio/servicemenus/`): *Extract here into a new folder
  (ProZipHL)* and *Extract to… (ProZipHL)* for a single archive of the types
  listed in the desktop entry, and *New archive with ProZipHL* for any
  selection of local files and folders, under *Actions* in the context menu.
  They run the existing `--extract-here`, `--extract-to` and `--compress`
  options. A unit test runs each entry's command line through the parser and
  keeps the archive types in step with the desktop entry; the `.deb` and Arch
  CI jobs check that the files are installed and removed. Tried by hand in
  Dolphin 22.12 (Plasma 5, `debian:12` container) and Fedora 43's Dolphin
  (Plasma 6, `fedora:43` container) under Xvfb, with a stand-in program that
  recorded the arguments (an accented archive name with a space, and two
  selected items); not yet on a real KDE desktop. Not in the AppImage or
  Flatpak, and no GNOME Files (Nautilus) entries yet.
- *Extract to… (ProZipHL)* in the Windows Explorer context menu of archive
  files (same installer component as *Extract here*) and the matching
  `--extract-to ARCHIVE` command-line option: the archive opens with the
  extraction window already shown, so the user picks the destination folder
  and the options (subfolder, folder structure, *Skip* / *Replace*); nothing
  is written before *Extract* is pressed. The Windows CI job checks the new
  registry entry and command, runs `--extract-to` on a ZIP with an accented
  name (nothing must be extracted) and checks that uninstalling removes the
  entry. New tests drive the window's start-up without drawing it. Not yet
  tried in File Explorer on real Windows 10/11 machines.
- Windows Explorer integration in the installer, as two optional components
  (ticked by default, per-user under `HKCU\Software\Classes`): ProZipHL in
  the *Open with* list of every extension it opens; *Open with ProZipHL* and
  *Extract here into a new folder* in the context menu of archive files
  (classic menu, under *Show more options* on Windows 11); and a *Send to →
  New archive with ProZipHL* shortcut for any selection of files and folders.
  The installer never changes the default program of a file type; an update
  removes the entries the user unticks, and the uninstaller removes only
  ProZipHL's own values. The Windows CI job checks the registry entries and
  commands, runs *Extract here* on a ZIP with accented names and checks that
  uninstalling keeps another program's *Open with* entry. Not yet tried in
  File Explorer on real Windows 10/11 machines.
- Command-line actions, used by the Windows entries and available everywhere:
  `--extract-here ARCHIVE` (extracts into a new folder named after the
  archive, next to it, with *Skip* for existing files and the usual limits,
  then shows the archive; asks for the password when needed) and
  `--compress PATH...` (opens *New archive* with those items). Unknown
  options and ambiguous combinations are now rejected with a message.
  Tests cover the parser, the "extract here" defaults (including a hostile
  `../` entry and a second run that must not overwrite user changes) and a
  check that the installer's extension list matches the program's.

- Tests for the formats ProZipHL opens but cannot create: single-stream GZ,
  BZ2, XZ and Zstandard files, ISO 9660 images (Rock Ridge / Joliet names),
  CPIO (newc) and AR archives are listed, verified and extracted byte for
  byte, and are reported as not modifiable. Hostile TAR archives (`../` and
  absolute names, a symbolic link followed by a file written "through" it,
  hard links pointing outside and inside the destination, an existing
  symbolic link in the destination) are checked to never write outside the
  chosen folder. The fixtures are written at run time by libarchive, so no
  binary file is committed. README format table updated accordingly.
- Flatpak bundle for x86_64 Linux (`packaging/flatpak/it.hackinglabs.ProZipHL.yml`,
  `packaging/build-flatpak.sh`), on the Freedesktop 26.08 runtime, which
  provides libarchive. The Cargo dependencies are vendored from `Cargo.lock`
  so the build runs offline inside the Flatpak sandbox, where the test suite
  also runs. The application has no network permission (ProZipHL works
  offline and the sandbox enforces it) and can access the home folder; other
  locations go through the file chooser portal. A new CI job builds it in a
  privileged `fedora:43` container, installs the bundle, checks its
  permissions and contents, opens a ZIP archive with non-ASCII names on a
  virtual display and removes it (`packaging/test-flatpak.sh`). Not yet
  verified on real desktops; not on Flathub (that also needs an AppStream
  metainfo file, see #3); not signed.
- AppImage for x86_64 Linux (`packaging/build-appimage.sh`): one file that
  runs without installation on distributions with glibc 2.35 or newer.
  libarchive and the libraries it needs are bundled (with their Debian
  copyright files and source-package versions; libarchive is Ubuntu 22.04's
  3.6.0 with Ubuntu's security fixes, updated only by a new AppImage); OpenGL,
  X11/Wayland and the C library come from the system. The packaging tools
  (linuxdeploy, appimagetool, AppImage runtime) are pinned release files
  checked against SHA-256 sums. New CI jobs build it in an `ubuntu:22.04`
  container and test it in `debian:12`, `fedora:43` and `archlinux:latest`
  containers: contents check, then the AppImage opens a ZIP archive with
  non-ASCII names and draws its window on a virtual display
  (`packaging/test-appimage.sh`). Not yet verified on real desktops; not
  signed; no built-in updates (by design: ProZipHL makes no network
  connections).
- Arch Linux package: `packaging/arch/PKGBUILD` (with `.SRCINFO`, ready for a
  future AUR submission) builds the tagged release from source and runs the
  test suite in `check()`. `packaging/build-arch.sh` builds the same PKGBUILD
  from the current checkout; a new CI job does so in an
  `archlinux:base-devel` container, installs the package with `pacman`,
  starts the program once on a virtual display (Xvfb) and removes it
  (`packaging/test-arch.sh`). Not yet verified on real Arch desktops; not
  published in the AUR.
- Test that *Verify* reports corrupted ZIP and 7Z archives, by @vashisht-k
  in [#11](https://github.com/hackinglabs-stack/proziphl/pull/11).

### Changed

- The corrupted-ZIP test reads the payload offset from the local file
  header's name and extra-field lengths, so the corruption always lands in
  the compressed data, by @vashisht-k in
  [#22](https://github.com/hackinglabs-stack/proziphl/pull/22). A follow-up
  asserts the local-header signature first.
- The command line now rejects a repeated action option (for example
  `--extract-here` twice) instead of ignoring the repetition.
- RPM package for Fedora and compatible distributions
  (`packaging/build-rpm.sh`). A new CI job builds it in a `fedora:43`
  container, runs the test suite there (also in a non-UTF-8 locale), installs
  the package, starts the program once on a virtual display (Xvfb) and
  removes it (`packaging/test-rpm.sh`). Not yet verified on real Fedora
  desktops; the package is not signed.

### Changed

- `--screenshot` (used by the automated start-up tests) now saves the image
  but exits with an error when the window is showing an error message, so the
  CI smoke tests catch an archive that fails to open.

### Fixed

- Extracting an archive opened through a bare file name (for example
  `proziphl a.zip` from a terminal) no longer proposes an empty destination
  folder.
- Archives with non-ASCII entry names (for example `città.txt` in a ZIP made
  by another program) could not be opened, and 7Z archives created from the
  window could lose such names, when ProZipHL ran on X11 in a session without
  a UTF-8 locale (`LANG` unset or `C`, as in minimal sessions and containers).
  winit's X11 back-end resets the C library's character locale when the window
  is created, undoing ProZipHL's UTF-8 fallback; ProZipHL now restores it
  after the window is created. Covered by a new test that reproduces the
  reset in a child process.

### Security

- Updated `rfd` (native file dialogs) from 0.15 to 0.17 to drop `zbus` 5,
  affected by RUSTSEC-2026-0724 / GHSA-pw6x-mf6v-82h4 (a D-Bus message with
  an unknown header field could cut the program off from the session bus,
  so the Linux file dialogs could stop working; a denial of service, no data
  exposure). rfd 0.17 talks to the desktop portal through the system
  `libdbus-1` loaded at run time (falling back to zenity, as before), so
  about 40 Rust crates leave the build and none is added. The `.deb` and
  `.rpm` now list `libdbus-1` explicitly.
- Free-disk-space reserve during extraction: ProZipHL keeps at least 256 MiB
  free on the destination volume. It checks each file's declared size before
  writing it and re-checks the space actually left every 32 MiB written, then
  stops with a "disk full" error and removes the partially written file.
  Uses `statvfs` on Unix and `GetDiskFreeSpaceExW` on Windows; adds `libc`
  (MIT OR Apache-2.0, already a transitive dependency) as a direct Unix
  dependency. Covered by new tests.
- Decompression-bomb limits during extraction: ProZipHL stops with an error
  (and removes the partially written file) when an extraction would write more
  than 1 TiB, when the bytes written exceed 10,000 times the archive size
  after the first GiB, or when an archive has more than 1,000,000 entries
  (the entry cap also bounds the memory used to list an archive). Limits are
  enforced on decompressed bytes, not on sizes declared in entry headers.
  Covered by new tests, including a raw gzip stream with no declared size.

## [1.0.1] - 2026-12-18

First release with Windows files (installer and portable ZIP). They are built
and tested in CI on `windows-latest` (Windows Server), are **not code-signed**
and have **not yet been verified on real Windows 10 or 11 machines**.

### Fixed

- The Windows build script stopped with "missing XmlLite.dll": current MSYS2
  libarchive imports this Windows system DLL, which is now recognised as part
  of Windows instead of being looked for among the bundled DLLs.

- 7Z archives created in a non-UTF-8 environment (for example `LANG=C`) lost
  the names of entries containing non-ASCII characters, and 7Z archives with
  such names could not be opened in that environment. ProZipHL now selects a
  UTF-8 character locale at start-up on Unix.

### Added

- Windows 10/11 x64 packages: a per-user NSIS installer (Italian and English,
  licence page, optional desktop shortcut, Windows 10+ and x64 checks, refuses
  to overwrite a running ProZipHL, complete uninstall entry) and a portable
  ZIP, both built by `packaging/build-windows.sh`. The installer is named
  `ProZipHL-<version>-Setup-Windows-x64.exe` (one file for Windows 10 and 11).
- `ProZipHL.exe` now carries the program icon, version information and an
  application manifest (Windows 10/11, per-monitor DPI awareness, user rights
  only); the window and taskbar show the ProZipHL icon on every platform.
- CI job on `windows-latest`: Clippy and tests for `x86_64-pc-windows-gnu`,
  installer and portable ZIP built, silent install, one start of the installed
  program with a screenshot, silent uninstall and clean-up checks; the
  packages are uploaded as the `proziphl-windows` artifact.
- Windows installation guide in English and Italian (`docs/install-windows.md`,
  `docs/install-windows.it.md`).

- Regression and safety tests: non-ASCII names in 7Z, path traversal entries
  (`../`, nested `..`, backslashes), *Skip* never overwriting existing files,
  and extraction never following a symbolic link inside the destination.
- Continuous integration on GitHub Actions: formatting, Clippy with warnings
  as errors, tests (also under `LC_ALL=C`), `cargo deny` (advisories and
  licences) and a `.deb` package built, installed and removed on Ubuntu.
- Project documentation: English README (Italian moved to `README.it.md`),
  `CONTRIBUTING.md`, `CODE_OF_CONDUCT.md`, `SECURITY.md`, `ROADMAP.md`,
  `CLAUDE.md`, issue templates and a format-support table.

### Changed

- Minimum supported Rust version declared as 1.89.
- Clippy warnings fixed.

## [1.0.0] - 2026-12-15

### Added

- First public release: browse, extract, verify and preview archives through
  libarchive; create and modify ZIP and 7Z archives; AES-256 passwords for ZIP;
  `.deb` package for Debian/Ubuntu.

[Unreleased]: https://github.com/hackinglabs-stack/proziphl/compare/v1.0.1...HEAD
[1.0.1]: https://github.com/hackinglabs-stack/proziphl/compare/v1.0.0...v1.0.1
[1.0.0]: https://github.com/hackinglabs-stack/proziphl/releases/tag/v1.0.0
