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
- Windows build in CI (`windows-latest`, MSYS2/MinGW libarchive): Clippy,
  tests, NSIS installer and portable ZIP as artifacts, silent install, one
  start of the program, uninstall. Installer with icon, Italian/English,
  optional desktop shortcut and complete uninstall entry.

## Next (1.0.x)

1. **Windows on real machines**: verify the installer and the portable ZIP on
   real Windows 10 and Windows 11 x64 machines (install, open/create/extract,
   update, uninstall) and record the results. The CI part is done (see above).
2. **Windows installer, next steps**: the optional *Open with* entries, the
   Explorer context menu (*Open*, *Extract here*, *Extract to…*) and *Send to
   → New archive* are done and tested in CI (registry, commands, clean
   uninstall); still to do: try them in File Explorer on real Windows 10/11
   machines. NSIS is kept because it is
   already in place, supports per-user installs without admin rights and can
   be built on Linux and Windows.
3. **Decompression-bomb limits**: done in the code (total size, compression
   ratio and entry count, with tests), plus a free-disk-space reserve
   (256 MiB, checked before each file and every 32 MiB written). All four
   values can be changed, within bounded ranges, in the *Safety limits*
   section of the *Extract* window (kept for the session only). Possible
   later: save them between sessions (needs a settings file).
4. **Format tests**: done for single-stream GZ/BZ2/XZ/ZST, ISO 9660, CPIO and
   AR (list, verify, extract) and for hostile TAR archives (extraction
   safety), with fixtures written at run time by libarchive. Still to do:
   ordinary TAR / TAR.GZ/XZ/ZST listing and extraction (good first issue #5),
   LZ4, CAB and LZH, and RAR (read-only; needs a small committed fixture,
   since RAR cannot be created with free tools).
5. **Linux packages**: RPM (Fedora) and PKGBUILD (Arch Linux) are done:
   each is built in CI in a Fedora 43 / Arch Linux container and
   smoke-tested there (install, start on a virtual display, remove). The
   AUR submission needs an AUR account (owner decision). The AppImage is
   done too: built on Ubuntu 22.04 and tested in CI on Debian 12, Fedora 43
   and Arch Linux containers (contents, opening an archive, start). The
   Flatpak bundle is done too: built in CI in a privileged Fedora 43
   container on the Freedesktop 26.08 runtime, installed, checked for no
   network permission, opening an archive and removed. Still to do: an
   AppStream metainfo file, then a Flathub submission (owner decision), and
   verification of all Linux packages on real desktops.
6. **Linux file managers**: KDE Dolphin service menus (*Extract here*,
   *Extract to…*, *New archive*) are done in the `.deb`, `.rpm` and Arch
   packages, tried in Dolphin on Plasma 5 and 6 in containers. Nemo
   (Cinnamon) actions with the same three entries are done too, tried in
   Nemo 5.6 and 6.4 in containers. GNOME Files (Nautilus) entries are done
   as a nautilus-python extension, tried in Nautilus 49 in a container.
   Thunar (Xfce) uses ProZipHL through thunar-archive-plugin when ProZipHL is
   the default archive application, tried in Thunar 4.20 in a container.
   A one-click *Compress to ZIP* entry (`--compress-zip`) is in Dolphin,
   Nemo, Nautilus and the Windows *Send to* menu (Thunar's plug-in offers
   only its own *Create Archive…*).
   Still to do: a check on real desktops.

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
