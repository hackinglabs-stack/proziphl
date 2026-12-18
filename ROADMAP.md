# Roadmap

This roadmap is realistic rather than promotional: items move to "done" only
once they are implemented **and** verified. Version 1.0.0 was published before
the hardening work below; the next releases (1.0.x / 1.1) focus on verified
cross-platform support and safety.

## Done

- ZIP and 7Z create / modify / extract, AES-256 for ZIP, integrity check,
  text preview (tested on Linux).
- Extraction safety: path traversal, absolute paths, Windows reserved names,
  symbolic links in the destination, *Skip* as default (tested on Linux).
- CI on Linux with formatting, Clippy, tests, `cargo deny`, `.deb` build.

## Next (1.0.x)

1. **Windows build in CI** (`windows-latest`, MSYS2/MinGW libarchive) running
   the test suite, producing the NSIS installer and a portable ZIP as CI
   artifacts. Then verification on real Windows 10 and 11 machines.
2. **Windows installer improvements**: icon, optional desktop shortcut,
   optional file associations, Explorer context menu (compress / extract),
   English installer language, clean uninstall. NSIS is kept because it is
   already in place, supports per-user installs without admin rights and can
   be built on Linux and Windows.
3. **Decompression-bomb limits**: configurable caps on total extracted size and
   entry count, with tests.
4. **Format tests** for TAR, TAR.GZ/XZ/ZST, single-stream GZ/XZ/BZ2, ISO and
   RAR (read-only) using small fixtures.
5. **Linux packages**: AppImage, RPM (Fedora), PKGBUILD (Arch/AUR), Flatpak,
   each built in CI and smoke-tested (install, start, remove) where possible.

## Later (1.1+)

- English UI and runtime language selection (Italian / English).
- Progress bar with cancellation for long operations; multithreading where it
  helps.
- Search inside archives; drag and drop out of the window.
- Multi-volume archives; TAR-family creation; Zstandard creation.
- Light theme in addition to the dark theme; accessibility review; HiDPI
  verification.
- A reusable library crate (`proziphl-core`) and a command-line interface,
  useful for automation and for integration in other Rust applications.
- macOS and Windows ARM64 evaluation.
- Code signing of Windows executables (requires a certificate owned by the
  association).
