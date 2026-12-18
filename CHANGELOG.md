# Changelog

All notable changes to this project are documented in this file.
The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/)
and the project follows [Semantic Versioning](https://semver.org/).

## [Unreleased]

### Fixed

- 7Z archives created in a non-UTF-8 environment (for example `LANG=C`) lost
  the names of entries containing non-ASCII characters, and 7Z archives with
  such names could not be opened in that environment. ProZipHL now selects a
  UTF-8 character locale at start-up on Unix.

### Added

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

[Unreleased]: https://github.com/hackinglabs-stack/proziphl/compare/v1.0.0...HEAD
[1.0.0]: https://github.com/hackinglabs-stack/proziphl/releases/tag/v1.0.0
