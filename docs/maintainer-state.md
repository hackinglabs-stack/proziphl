# Maintainer state

Persistent state of the autonomous maintainer runs (read at the start of each
run, updated with each run's pull request). Newest entries first in each list.

## Current status (2027-01-02)

- Version on `main`: 1.0.1. Release `v1.0.1` (2026-12-18): `.deb`, Windows
  installer `ProZipHL-1.0.1-Setup-Windows-x64.exe` and portable ZIP, all built
  by CI on `main` and attached with SHA-256 checksums. Earlier: `v1.0.0`
  (`.deb` only).
- Code: Rust 2024, egui/eframe 0.33 GUI, libarchive via FFI (`src/archive_sys.rs`).
  Create/modify: ZIP, 7Z. Read: everything libarchive supports.
- MSRV: 1.89 (verified locally with `cargo +1.89 check --locked`; 1.88 fails
  because `uuid` 1.29 needs 1.89).
- CI: `.github/workflows/ci.yml` (Linux tests, MSRV, cargo-deny, .deb build +
  install/remove), and a `windows-latest` job (MSYS2 MINGW64, GNU toolchain:
  Clippy, tests, NSIS installer + portable ZIP, silent install/start/uninstall).
  Windows not yet verified on real Windows 10/11 machines. A `fedora:43`
  container job (tests, `.rpm` build, install, Xvfb start, remove) was added
  in run 5 (PR #13, merged; CI on `main` 3f1cc39 green on all 6 jobs).
- Branch protection on `main`: none (reported to the owner).
- Open PRs from others: #25 by @Anshieee (first-time contributor, closes
  good first issue #23, only `packaging/test-rpm.sh`): reviewed and APPROVED
  in run 13 after a local `fedora:43` run (tests, RPM build, new smoke test
  OK); NOT merged because its CI run 52061380758 is `action_required` (owner
  must press "Approve and run workflows"). Merge when CI is green; then fix
  the header comment of `test-rpm.sh` ("start the GUI" -> "open an archive")
  as promised in the review, update CHANGELOG/Contributors, thank the author,
  and open a new good first issue (#23 closes). #22 by @vashisht-k merged in run 12
  (squash a9a2588, closed #12); #11 (same author) merged in run 7.
- Open issues from others: none.
- AppImage (run 8): `packaging/build-appimage.sh` (Ubuntu 22.04 build,
  linuxdeploy 1-alpha-20251107-1 + appimagetool 1.9.1 + type2-runtime
  20251108, all pinned by SHA-256) and `packaging/test-appimage.sh`; CI jobs
  `appimage` (ubuntu:22.04 container) and `appimage-test` (debian:12,
  fedora:43, archlinux:latest). Bundles libarchive 3.6.0 (Ubuntu) + deps.
- Flatpak (run 9): `packaging/flatpak/it.hackinglabs.ProZipHL.yml`
  (Freedesktop 26.08 runtime + rust-stable SDK extension; libarchive 3.8.9
  from the runtime; deps vendored by `packaging/build-flatpak.sh` into
  `target/flatpak-vendor`; tests run in the build sandbox; finish-args:
  ipc, wayland, fallback-x11, dri, filesystem=home, no network) and
  `packaging/test-flatpak.sh`; CI job `flatpak` (privileged fedora:43
  container). No AppStream metainfo yet (issue #3), not on Flathub.
- Arch Linux: `packaging/arch/PKGBUILD` (+ `.SRCINFO`) and an
  `archlinux:base-devel` CI job (run 7). Not in the AUR (owner account).
- Format tests (run 10): `src/archive/tests/formats.rs` writes fixtures at
  run time with libarchive's writers (test-only FFI in `archive_sys.rs`):
  single-stream GZ/BZ2/XZ/ZST, ISO 9660, CPIO newc, AR (list/verify/extract)
  and hostile TAR (traversal, symlink, hard links). 26 tests in total.
  TAR/TAR.GZ/XZ/ZST ordinary tests left to good first issue #5.
- Windows Explorer integration (run 11): installer sections "Open with"
  (OpenWithProgids + `Applications\ProZipHL.exe`, ProgID
  `ProZipHL.Archive`) and "context menu + Send to"
  (`SystemFileAssociations\.<ext>\shell\ProZipHL.Open/.ExtractHere`,
  `$SENDTO` shortcut with `--compress`), both ticked by default, HKCU only,
  never the default program; removed at the start of each install (so
  unticking works on update) and by the uninstaller (own values only).
  CLI: `--extract-here ARCHIVE`, `--compress PATH...` (`parse_args` in
  `src/main.rs`). Run 12 added "Extract to..." (`--extract-to ARCHIVE`:
  opens the archive with the extraction dialog shown; `Job::Open {
  then_extract }`). Extension lists in `proziphl.nsi` checked against
  `EXTENSIONS` by a unit test. Not yet clicked in Explorer on real
  Windows 10/11.
- KDE Dolphin service menus (run 13): `packaging/kde/proziphl-extract.desktop`
  (Extract here / Extract to..., single archive, MimeType = app desktop
  entry) and `packaging/kde/proziphl-compress.desktop` (New archive, all/all),
  installed to `/usr/share/kio/servicemenus/` by the deb, rpm and Arch
  packages. Unit test `kde_service_menus_run_the_matching_actions` in
  `src/main.rs`. Tried by hand under Xvfb with a stand-in `proziphl` that
  logs its arguments: Dolphin 22.12 / KIO 5.103 (debian:12, Plasma 5) and
  Fedora 43's Dolphin (Plasma 6); all three actions pass the right
  arguments. Not in AppImage/Flatpak; no Nautilus/Nemo/Thunar yet. The
  Arch PKGBUILD on main now installs files absent from the v1.0.1 tag
  (bump pkgver at the next release).
- Nemo actions (run 14): `packaging/nemo/proziphl-{extract-here,extract-to,
  compress}.nemo_action` (Quote=double, UriScheme=file,
  Dependencies=proziphl; Mimetypes = app desktop entry), installed to
  `/usr/share/nemo/actions/` by the deb, rpm and Arch packages. Unit test
  `nemo_actions_run_the_matching_actions` simulates Nemo's expansion (5.6+
  escapes `\ " $ backtick` inside double quotes via
  eel_str_escape_double_quoted_content; <5.6 does not escape) and
  g_shell_parse_argv. Clicked under Xvfb with a stand-in `proziphl` in Nemo
  5.6.4 (debian:12) and 6.4.5 (fedora:43): all paths exact. Fedora dnf in
  Docker: add `&protocol=https` to metalinks and disable the openh264 repo.
- Nautilus extension (run 15): `packaging/nautilus/proziphl-nautilus.py`
  (nautilus-python; Nautilus API 4.1/4.0/3.0; same three entries; labels
  it/en from LANGUAGE/LC_ALL/LC_MESSAGES/LANG; GLib.spawn_async with an argv
  list), installed to `/usr/share/nautilus-python/extensions/` by deb
  (Suggests python3-nautilus), rpm (Suggests nautilus-python) and Arch
  (optdepends python-nautilus). Tests: `packaging/test-nautilus.py` with
  stand-in gi modules, run by the Linux CI job. Clicked under Xvfb in
  Nautilus 49.6 (fedora:43, run as a non-root user inside
  `dbus-run-session`, `GSK_RENDERER=cairo`); loaded with the real 3.0
  (ubuntu:22.04) and 4.0 (debian:12) typelibs.
- Thunar (run 16): `packaging/thunar/proziphl.tap` for thunar-archive-plugin
  (the plug-in runs `<desktop-id>.tap ACTION FOLDER FILE...` when the app is
  the only/default archive manager with a wrapper; create needs the app to
  handle tar/compressed-tar/zip). Installed to
  `/usr/libexec/thunar-archive-plugin/` (deb: Debian 12, Ubuntu 24.04;
  rpm: Fedora 43) and `/usr/lib/xfce4/thunar-archive-plugin/` (Arch);
  Ubuntu 22.04 uses `/usr/lib/x86_64-linux-gnu/...` but our deb needs glibc
  2.36 anyway. New CLI option `--destination DIR` (extract-here/extract-to;
  needed for the drag-and-drop "Extract here", whose FOLDER is the drop
  target); `ExtractOptions::inside`. Unit test
  `thunar_archive_plugin_wrapper_runs_the_matching_actions` runs the tap
  with a stub `proziphl` (unix only). Clicked in Thunar 4.20.9 +
  plug-in 0.6.0 (fedora:43, Xvfb, real binary): all three menu entries OK;
  the right-button drag menu did not show "Extract here" (not reproduced,
  documented as unverified). Debian path: libexec from Debian 12.
- Compress to ZIP (run 17): `--compress-zip PATH...` (`Launch::CompressZip`,
  `Job::CompressZip`, `archive::zip_next_to`: folder of the first item; name
  = file stem / folder name for one item, parent folder name for several,
  "Archivio" fallback; " (2)".." (1000)" on taken names, checked with
  `symlink_metadata`; `create` never overwrites anyway). Entries: KDE
  `compressZip` action, `packaging/nemo/proziphl-compress-zip.nemo_action`
  (deb/rpm/Arch), Nautilus `compress-zip` entry, NSIS second Send To
  shortcut `$(SendToZipName)` (removed in REMOVE_SHELL_INTEGRATION). Windows
  CI job runs it next to an existing ZIP. Entries not clicked in the real
  file managers yet (unit tests only); binary run under Xvfb.
- Extraction has decompression-bomb limits (`archive::Limits`: 1 TiB total,
  10,000:1 ratio after 1 GiB, 1,000,000 entries) and a 256 MiB free-space
  reserve (run 6). Run 18 made them adjustable in the UI: collapsed
  "Limiti di sicurezza" section of the Extract dialog (`limits_editor` in
  `src/interface.rs`), bounded by `Limits::{TOTAL_GIB, RATIO, ENTRIES,
  RESERVE_MIB}` and `Limits::bounded()` (ratio grace stays default); values
  kept in `ProZip::limits` for the session only (no settings file exists
  yet); CLI "Extract here" keeps the defaults; QuotaExceeded/StorageFull
  errors of extract jobs get a hint (`LIMITS_HINT`).

## Run log

### 2027-01-02 — run 18 (safety limits in the Extract dialog)

- CI on `main` (7d728c2) green on all 12 jobs. PR #25 (@Anshieee):
  unchanged, CI run 52061380758 still `action_required`; not merged. No new
  issues, PRs or comments; nothing from @Pietro00x. Good first issues
  open: #2, #3, #5, #23 (4).
- Roadmap: adjustable decompression limits (see current status). Local
  checks (Ubuntu 24.04 container; libarchive-dev reinstalled with apt):
  fmt, clippy -D warnings, 47 tests (also LC_ALL=C); mutation checks
  (no `bounded()` on confirm; no hint) each make a new test fail; the
  dialog (debug build) drawn under Xvfb with LANG=C/LC_ALL=C and the section
  forced open (temporary change, reverted), screenshot checked. cargo-deny
  not run locally (dependencies unchanged; CI runs it). Windows not built
  locally (no platform-specific code added; Windows CI runs the tests).

### 2027-01-01 — run 17 (Compress to ZIP)

- CI on `main` (2c15055) green on all 12 jobs. PR #25 (@Anshieee):
  unchanged, CI run 52061380758 still `action_required`; not merged. No new
  issues, PRs or comments; nothing from @Pietro00x. Good first issues
  open: #2, #3, #5, #23 (4).
- Roadmap: one-click Compress to ZIP (see current status). Local checks
  (Ubuntu 24.04 container; libarchive-dev reinstalled with apt): fmt,
  clippy -D warnings, 41 tests (also LC_ALL=C), 6 Python tests; mutation
  check (`--compress-zip` parsed as `--compress`) fails 3 tests; NSIS
  script compiled with makensis 3.09 -WX (dummy payload); release binary
  under Xvfb with LANG=C/LC_ALL=C next to an existing "Foto è.zip": created
  "Foto è (2).zip" with the folder, old file untouched, screenshot checked;
  `.deb` built and contents checked.
- Bug found by the new Windows CI step: ZIP names written on Windows were
  in the ANSI code page without the UTF-8 flag (entries read back as
  "Prova \ufffd/citt\ufffd.txt" by .NET). Fixed in the same PR with the zip
  format option `hdrcharset=UTF-8`; test
  `zip_entry_names_are_utf8_with_the_utf8_flag` (passes on Linux with or
  without the fix; the Windows CI `cargo test` is the real regression
  check). cargo-deny not run locally
  (dependencies unchanged; CI runs it). Xvfb needed libxkbcommon-x11-0 and
  Mesa from apt.

### 2026-12-31 — run 16 (Thunar, --destination)

- CI on `main` (93b0a55) green on all 12 jobs. PR #25 (@Anshieee):
  unchanged, CI run 52061380758 still `action_required`; not merged. No new
  issues, PRs or comments; nothing from @Pietro00x. Good first issues
  open: #2, #3, #5, #23 (4).
- Roadmap: Thunar via thunar-archive-plugin (see current status). Local
  checks (Ubuntu 24.04 container; libarchive-dev reinstalled with apt;
  dockerd started by hand, containers need `--network host` for the
  proxy): fmt, clippy -D warnings, 39 tests (also LC_ALL=C); mutation
  check (tap without `--destination`) makes the Thunar test fail; `.deb`
  built, tap path and Suggests checked. cargo-deny not run locally
  (dependencies unchanged; CI runs it). Plug-in paths checked in
  ubuntu:22.04/24.04, debian:12, fedora:43, archlinux containers.

### 2026-12-30 — run 15 (Nautilus extension)

- CI on `main` (ba31063) green on all 12 jobs. PR #25 (@Anshieee):
  unchanged, CI run 52061380758 still `action_required`; not merged. No new
  issues or comments; nothing from @Pietro00x.
- Roadmap: GNOME Files (Nautilus) context menu (see current status).
  Local checks (Ubuntu 24.04 container; libarchive-dev reinstalled after
  `apt-get update`; dockerd started by hand): fmt, clippy -D warnings, 36
  tests (also LC_ALL=C), 6 Python tests; `.deb` built, contents and
  Suggests checked. In fedora:43 + Nautilus 49.6 under Xvfb: entries shown
  only where expected (screenshots checked), exact argv for accents,
  quotes, `$`, backticks and two items; with the real binary "Extract here"
  extracted into a new folder. cargo-deny not run locally (dependencies
  unchanged; CI runs it).

### 2026-12-29 — run 14 (Nemo actions)

- CI on `main` (5c9f806) green. PR #25 (@Anshieee): unchanged, CI run
  52061380758 still `action_required` (owner must approve); not merged. No
  new issues; one thank-you comment by @vashisht-k on #22 (no reply
  needed). Nothing from @Pietro00x.
- Roadmap: Nemo (Cinnamon / Linux Mint) actions, see current status. Local
  checks (Ubuntu 24.04 container; libarchive-dev reinstalled with apt;
  dockerd started by hand): fmt, clippy -D warnings, 36 tests (also
  LC_ALL=C); `.deb` built, contents checked. cargo-deny not installed
  locally (dependencies unchanged; CI runs it).

### 2026-12-28 — run 13 (PR #25 review, KDE Dolphin service menus)

- CI on `main` (836da12) green on all 12 jobs. New PR #25 by @Anshieee
  (first-time contributor, "Developed and tested with AI assistance with
  OpenCode"): full diff read (only `packaging/test-rpm.sh`; no workflows,
  build scripts or deps). Ran in a `fedora:43` container without
  credentials: 34 tests (also LC_ALL=C), `build-rpm.sh`, the PR's
  `test-rpm.sh` -> OK. Review APPROVE (one non-blocking wording nit I will
  fix myself). Not merged: CI `action_required`. No new issues/comments.
- Roadmap: KDE Dolphin service menus (see current status). Local checks
  (Ubuntu 24.04 container; libarchive-dev reinstalled with apt): fmt,
  clippy -D warnings, 35 tests (also LC_ALL=C). Docker containers for the
  Dolphin checks: dockerd already running; Debian apt needs https sources
  and the proxy CA copied to /etc/ssl/certs/ca-certificates.crt.
- New advisory RUSTSEC-2026-0724 (zbus < 6.9, D-Bus DoS; published
  2026-12-26) made the cargo-deny CI job red (on `main` too). Fixed in the
  same PR #26: rfd 0.15.4 -> 0.17.2 (no ashpd/zbus; dlopens libdbus-1,
  zenity fallback kept), ~40 crates removed, none added; `.deb` depends on
  libdbus-1-3, `.rpm` requires libdbus-1.so.3. Local: cargo-deny all ok
  (advisories fail on main), `cargo +1.89 check` OK (uuid, which forced
  MSRV 1.89, is gone; MSRV left at 1.89). File dialog checked in fedora:43
  under Xvfb, current main vs. the fix: GTK chooser with the "Archivi"
  filter appears with the portal on a session bus and without a session
  bus. Issue #6 (unmaintained zvariant/zbus_names) now only ttf-parser:
  update it after merge.

### 2026-12-27 — run 12 (PR #22 merged, "Extract to..." entry)

- PR #22 (@vashisht-k, closes good first issue #12): full diff read (one
  test in `src/archive.rs`, no deps/workflows). Local checks on the head
  (already based on current `main`): fmt, clippy -D warnings, 31 tests
  (also LC_ALL=C). CI on the head green on all 12 jobs. Review APPROVE,
  merged (squash a9a2588), thank-you comment. No blocking or issue-worthy
  non-blocking points; the PK\x03\x04 signature assert promised in the
  review was added in the run-12 PR.
- Note for the owner: the owner's e-mail reply on issue #12 (14:12 UTC
  comment) published the full e-mail signature (phone numbers, addresses,
  tax code); a clean duplicate comment exists. Suggested to delete the
  e-mail one (owner decision; not touched).
- Roadmap: Windows Explorer "Extract to... (ProZipHL)" + `--extract-to`
  (dialog opens after the archive is listed; nothing written before
  "Estrai"). 3 new headless interface tests (34 total); mutation check:
  the main test fails without the dialog line. Command line rejects a
  repeated action option. Windows CI job checks the verb, runs
  `--extract-to` and checks uninstall. Installer script compiled with
  makensis 3.09 -WX (dummy payload; ASCII "..." in the verb names because
  the .nsi has no BOM). GUI under Xvfb with LANG=C/LC_ALL=C: dialog shown
  over "Prova è.zip", nothing extracted (screenshot checked).
- New good first issue #23 (RPM smoke test opens an archive). Open good
  first issues: #2, #3, #5, #23 (4).

### 2026-12-26 — run 11 (Windows Explorer integration)

- No external PRs, issues or comments. CI on `main` (a972d4e) green on all
  12 jobs. Good first issues open: #2, #3, #5, #12 (4). #2 (--help /
  --version) should now build on `parse_args`; comment added after merge.
- Roadmap: Windows installer "Open with", context menu (Open / Extract
  here) and "Send to → New archive"; `--extract-here` / `--compress`
  command-line actions; `ExtractOptions::next_to` (also fixes an empty
  destination for archives opened by a bare file name). 5 new tests
  (31 total). Windows CI job extended (registry, commands, Extract here on
  an accented ZIP, uninstall keeps another program's OpenWithProgids value).
- Local checks (Ubuntu 24.04 container, libarchive 3.7.2 installed with
  apt again): fmt, clippy -D warnings, 31 tests (also LC_ALL=C); GUI under
  Xvfb with LANG=C: `--extract-here` on "Prova è.zip" extracted both files
  into "Prova è/" and showed the archive; `--compress` showed the two items
  on New archive (screenshots checked). Installer script compiled with
  makensis 3.09 -WX using a dummy payload; not run (no Windows/Wine here).
  Windows behaviour verified only by the CI job on the PR.
- CI fixes on the PR: `CreateDirectory "$SENDTO"` before the shortcut
  (defensive), and the CI accepts either Send to name: the runner's silent
  install used English ("New archive with ProZipHL.lnk"), so silent
  installs follow the Windows display language, not always Italian (guides
  corrected).

### 2026-12-25 — run 10 (format tests)

- No external PRs, issues or comments. CI on `main` (c44176a) green on all
  12 jobs. Good first issues open: #2, #3, #5, #12 (4).
- Roadmap: tests for read-only formats and hostile TAR archives (see
  current status); README / README.it format table and safety section,
  CHANGELOG, ROADMAP. Checked that the hostile-TAR test fails if links are
  no longer skipped (temporary mutation, reverted).
- Local checks (Ubuntu 24.04 container, libarchive 3.7.2): fmt, clippy
  -D warnings, 26 tests (also LC_ALL=C). cargo-deny not installed locally
  (dependencies unchanged; CI runs it). libarchive-dev installed with apt.

### 2026-12-24 — run 9 (Flatpak)

- No external PRs, issues or comments. CI on `main` (5c90302) green on all
  11 jobs.
- Roadmap: Flatpak bundle (manifest, build/test scripts, CI job, README /
  README.it / CHANGELOG / ROADMAP). Verified locally in privileged
  `fedora:43` Docker containers (dockerd had to be started by hand): build
  with 20 tests passing inside the Flatpak sandbox, bundle installed
  (system and, like CI, `--user` as root), permissions checked (no network),
  test ZIP with accented names opened under Xvfb (screenshot checked: 2
  files), uninstalled.
- Local checks: fmt, clippy -D warnings, 20 tests (also LC_ALL=C).
  cargo-deny not installed locally (dependencies unchanged; CI runs it).
  libarchive-dev had to be installed with apt again.

### 2026-12-23 — run 8 (X11 locale bug, AppImage)

- No external PRs, issues or comments. CI on `main` (abea909) green on all
  7 jobs.
- Bug found by the new AppImage smoke test: winit's X11 back-end calls
  `setlocale(LC_CTYPE, "")` when it creates its event loop, undoing the
  C.UTF-8 fallback; with no UTF-8 `LANG`, ZIPs with non-ASCII names did not
  open ("Nome della voce non leggibile") and the 7Z name loss of run 1 could
  return. Fixed in PR #17, merged (squash 4345f89; CI on main green on
  all 7 jobs) (`init()` re-checks, called again after the window
  exists; child-process regression test verified to fail without the fix;
  `--screenshot` now exits 1 when the window shows an error). Reproduced
  and verified locally with the release build under Xvfb.
- Roadmap: AppImage (PR #18; CI green on all 11 jobs incl. the AppImage
  build and the three distribution tests, then merged). Verified locally: built in an
  ubuntu:22.04 container; `test-appimage.sh` passed in debian:12, fedora:43
  and archlinux:latest containers (contents, bundled libarchive used, test
  ZIP with accented names opened, window drawn, screenshot checked).
- Local checks: fmt, clippy -D warnings (Linux only; Windows target not
  installed in this container), 20 tests (also LC_ALL=C).

### 2026-12-22 — run 7 (PR #11 merged, Arch Linux PKGBUILD)

- PR #11 (@vashisht-k): CI run 50460907038 had become green (owner
  approved it). Re-ran locally on the branch merged into current `main`:
  fmt, clippy -D warnings, 19 tests (also LC_ALL=C) pass. Merged (squash
  07d24a6, "Closes #10"), thank-you comment posted, CHANGELOG and README
  Contributors updated in the run-7 PR.
- Roadmap: Arch Linux packaging (PKGBUILD for the v1.0.1 tag with
  sha256, `.SRCINFO`, `packaging/build-arch.sh` from the checkout,
  `packaging/test-arch.sh`, CI job). Verified locally in an
  `archlinux:base-devel` Docker container: release PKGBUILD built from the
  real v1.0.1 tarball (checksum passed, 9 tests in check()), checkout build
  (19 tests in check()), pacman install, GUI kept running 5 s under Xvfb,
  pacman -Rns. namcap: only expected dlopen "may not be needed" warnings
  and an ld-linux note; `gcc-libs` replaced by `libgcc` per namcap.
- Good first issues open: #2, #3, #5, #12 (4).

### 2026-12-21 — run 6 (free-disk-space reserve)

- PR #15: `docs/ucs-labs-artcraft.md` (UCS Labs / Craft analysis, draft
  proposal for the owner; nothing posted outside this repository).

- PR #11: no change; CI run 50460907038 still `action_required` (owner must
  press "Approve and run workflows"). Not merged. No new issues or comments.
- Roadmap: `Limits::min_free_bytes` (default 256 MiB), checked before each
  file against its declared size and every 32 MiB written against the space
  actually left (`statvfs` via `libc` on Unix, `GetDiskFreeSpaceExW` on
  Windows). 4 new tests (18 total). PR #14, merged (squash 725b489) after
  CI on its head was green on all 6 jobs (incl. `windows-latest` tests). `libc` added as a direct Unix dependency
  (already in Cargo.lock transitively; MIT OR Apache-2.0).
- Local verification (Linux container): fmt, clippy -D warnings (Linux and
  `x86_64-pc-windows-gnu`), 18 tests (also LC_ALL=C), cargo-deny 0.22.3
  (advisories, bans, licences, sources ok). Windows path not run locally.

### 2026-12-20 — run 5 (RPM package for Fedora)

- PR #11 (@vashisht-k, first contribution): full diff read (only a test in
  `src/archive.rs`); fmt, clippy -D warnings, tests and LC_ALL=C tests pass
  locally (15 tests); confirmed both archives fail in decompression (the
  flipped byte lands in the payload). Review APPROVE posted. Not merged:
  CI run 50460907038 is `action_required` (first-time contributor).
  Non-blocking point (payload offset ignores the 24-byte ZIP extra field)
  became good first issue #12.
- Roadmap: `packaging/build-rpm.sh` + `packaging/test-rpm.sh` and a Fedora 43
  CI job. Verified locally in a `fedora:43` Docker container (rustc 1.100
  from Fedora, libarchive 3.8.4): 14 tests (also LC_ALL=C), RPM built,
  installed with dnf, GUI kept running 5 s under Xvfb, removed. Docs
  (README/README.it platform table + install, CHANGELOG, ROADMAP).
- libarchive-dev was missing in this container; installed with apt.

### 2026-12-19 — run 4 (decompression-bomb limits)

- No external PRs or issues. CI on `main` (22fddeb) green on all 5 jobs.
- Added extraction limits on decoded bytes (total size, compression ratio,
  entry count) with 5 new tests (incl. a raw gzip stream with no declared
  size). README/README.it "Extraction safety" section, CHANGELOG, ROADMAP.
- Closed issue #4 (English NSIS installer): already done in PR #7. Opened a
  replacement good first issue #10 (corrupted-ZIP verify test). PR #9.
- Local verification (Linux container): fmt, clippy -D warnings, 14 tests
  (also LC_ALL=C). cargo-deny not installed locally (dependencies unchanged;
  CI runs it).

### 2026-12-18 — release 1.0.1

- PR #7 (Windows packages and CI job) merged at the maintainer's request
  after local Linux checks and green CI.
- Version 1.0.1; installer renamed `Setup-Windows-x64` (one file for
  Windows 10 and 11). Release assets come from the CI run on `main`, not
  from a local build. Still unsigned and not verified on real Windows 10/11.

### 2026-12-18 — run 2 (Windows 11 packages)

- Windows packaging: fixed `windows-dlls.py` (current MSYS2 libarchive imports
  the system `XmlLite.dll`, which stopped the build); exe resources (icon,
  version info, manifest) linked by `build-windows.sh` without a `build.rs`;
  installer gained Italian/English, licence page, optional desktop shortcut,
  Windows 10+/x64 checks, running-program check, full uninstall entry;
  portable ZIP added; window icon set from `packaging/proziphl-256.png`.
- `packaging/proziphl.ico` and `packaging/proziphl-256.png` were rendered from
  `packaging/proziphl.svg` (Chromium, sizes 16-256) and are committed as files.
- Local verification (Linux container): fmt, clippy (Linux and
  `x86_64-pc-windows-gnu`), tests (Linux, also `LC_ALL=C`), installer and
  portable ZIP cross-built with MSYS2 libarchive 3.8.11 and NSIS 3.09 with
  warnings as errors; exe resources inspected. Wine does not run in the
  container, so no Windows binary was executed locally.

### 2026-12-18 — run 1 (first run)

- Found `main` failing `cargo test` in a non-UTF-8 locale: 7Z writer dropped
  non-ASCII names under `LANG=C` (silent data loss) and the 7Z reader failed.
  Fixed by forcing a UTF-8 `LC_CTYPE` on Unix in `archive::init`; regression
  tests added. Also added Zip Slip / symlink / skip-overwrite tests.
- Fixed 5 Clippy warnings; Clippy now runs with `-D warnings`.
- Added CI, cargo-deny config, CLAUDE.md, English README (Italian moved to
  README.it.md), CONTRIBUTING, CODE_OF_CONDUCT, SECURITY, CHANGELOG, ROADMAP,
  issue/PR templates.
- Local verification (Linux container, Ubuntu 24.04): fmt, clippy -D warnings,
  8 tests (also with LC_ALL=C), cargo-deny, .deb build/install/remove. GUI not
  launched (no display).

## Decisions

- Windows installer: keep NSIS (already present, per-user install without
  admin, buildable on Linux and Windows). Revisit only if MSI is required.
- cargo-deny: transitive "unmaintained" advisories (ttf-parser via egui;
  zvariant, zvariant_derive, zbus_names via rfd/ashpd) are tracked in an issue
  rather than failing CI; vulnerabilities always fail.
- Locale: on Unix ProZipHL sets a UTF-8 `LC_CTYPE` (C.UTF-8 fallback) at start.

## Pending owner decisions / requests

- Enable branch protection on `main` (require CI) — owner only.
- `MECHANICS.md` / `mechanics.json` content: owner decision pending (see run
  report of 2026-12-18).
- First CI run for external contributors needs "Approve and run workflows".

## UCS Labs / ArtCraft proposal

- 2026-12-21 (run 6): analysis written in `docs/ucs-labs-artcraft.md`
  (no archive manager app in the Craft suite; craft-libs has craft-zip/tar/
  gzip; main gaps: libarchive FFI vs "safe Rust only", egui 0.33 vs 0.36,
  MIT vs MIT OR Apache-2.0). No GitHub Discussions in either organisation;
  closest channel: an issue in storytold/craft-anything (or their Discord).
- Status: NOT published. This session cannot write outside this repository;
  the draft text is in the doc for the owner to post once (owner decision).

## Next steps

1. Windows: ask testers to verify on real Windows 10/11 (installer,
   Explorer entries); then publish the Windows files with a release.
   "Extract to..." done (run 12). Possible next: "Compress to ZIP/7Z here"
   one-click entries. Linux: Dolphin done (run 13), Nemo done (run 14),
   Nautilus done (run 15), Thunar done (run 16), Compress to ZIP done
   (run 17; click-test the new entries in Dolphin/Nemo/Nautilus containers
   if useful).
2. Decompression limits: adjustable in the Extract dialog (run 18). Possible
   next: a small settings file to keep them (and other preferences) between
   sessions; an English UI (i18n) is a larger roadmap item.
3. Format tests: single streams, ISO, CPIO, AR, hostile TAR done (run 10).
   Left: TAR family (#5, good first issue), LZ4, CAB, LZH, RAR fixture.
4. Linux packages: all formats exist (deb, RPM run 5, PKGBUILD run 7,
   AppImage run 8, Flatpak run 9). Next: AppStream metainfo (#3, good
   first issue; Flathub needs it), then a release 1.0.2 with all packages
   (owner creates the tag/release). Consider upgrading the RPM/Arch/deb smoke tests to open an
   archive with `--screenshot` like the AppImage test.
   AUR publication needs the owner's AUR account.
5. UCS Labs / ArtCraft: analysis done; wait for the owner to post (or not).
   Then monitor replies; at most one reminder after 30 days of silence.
6. Keep >= 4 open, unassigned "good first issue" issues.
