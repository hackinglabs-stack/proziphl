# Maintainer state

Persistent state of the autonomous maintainer runs (read at the start of each
run, updated with each run's pull request). Newest entries first in each list.

## Current status (2026-12-18)

- Version on `main`: 1.0.0 (release `v1.0.0` with `proziphl_1.0.0_amd64.deb`).
- Code: Rust 2024, egui/eframe 0.33 GUI, libarchive via FFI (`src/archive_sys.rs`).
  Create/modify: ZIP, 7Z. Read: everything libarchive supports.
- MSRV: 1.89 (verified locally with `cargo +1.89 check --locked`; 1.88 fails
  because `uuid` 1.29 needs 1.89).
- CI: `.github/workflows/ci.yml` (Linux tests, MSRV, cargo-deny, .deb build +
  install/remove). No Windows CI yet.
- Branch protection on `main`: none (reported to the owner).
- Open PRs from others: none. Open issues from others: none.

## Run log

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

- Status: NOT published. Analysis not started yet (planned for a next run).
  This session's GitHub access is scoped to this repository only, so posting
  on UCS Labs repositories may require the owner to post the text manually.

## Next steps

1. Check CI result of the run-1 PR on `main`.
2. Windows CI job (windows-latest + MSYS2 libarchive): tests, NSIS installer
   and portable ZIP as artifacts.
3. Decompression-bomb limits (total size / entry count) with tests.
4. UCS Labs / ArtCraft analysis in `docs/ucs-labs-artcraft.md`.
5. Keep >= 4 open, unassigned "good first issue" issues.
