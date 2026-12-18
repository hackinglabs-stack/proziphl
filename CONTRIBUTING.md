# Contributing to ProZipHL

> **WE ARE LOOKING FOR TESTERS AND DEVELOPERS!** Help us improve ProZipHL, an
> open-source archive manager written in Rust. We are looking for Linux and
> Windows users, developers and contributors willing to test the software,
> report issues and help shape its future.
>
> **CERCHIAMO TESTER E SVILUPPATORI!** Aiutaci a sviluppare ProZipHL, un
> gestore di archivi open source realizzato in Rust. Cerchiamo utenti Linux e
> Windows, sviluppatori e collaboratori disponibili a testare il software,
> segnalare problemi e contribuire alla sua crescita.

Thank you for your interest! Issues and pull requests are welcome in English
or Italian; the code, comments and commit messages are in English.

## Ways to help

- **Test** ProZipHL on your distribution or Windows version and report what
  works and what does not (please include OS, version and how you installed it).
- **Report bugs** using the issue templates.
- **Pick a [good first issue](https://github.com/hackinglabs-stack/proziphl/labels/good%20first%20issue)**:
  each one describes the problem, the files to touch and when it is done.
- **Improve documentation and translations.**

Security problems must **not** be reported in public issues: see
[SECURITY.md](SECURITY.md).

## Development setup

```bash
# Debian / Ubuntu
sudo apt install build-essential pkg-config libarchive-dev
# Fedora
sudo dnf install gcc pkgconf libarchive-devel
# Arch Linux
sudo pacman -S base-devel libarchive

git clone https://github.com/<your-fork>/proziphl
cd proziphl
cargo run
```

Rust 1.89 or newer is required (edition 2024).

## Before opening a pull request

Run the same checks as CI:

```bash
cargo fmt --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
LC_ALL=C cargo test --locked
```

- Add tests for every bug fix (a regression test) and every new feature.
- Keep pull requests focused; reference the issue (`Closes #123`).
- Do not add dependencies without discussing them in an issue first: every
  dependency must have an MIT-compatible licence and pass `cargo deny check`.
- Changes to `.github/`, `build.rs`, `LICENSE` or dependencies always require
  a manual review by the maintainer.
- Never weaken the extraction safety checks (path traversal, symbolic links,
  overwrite protection). If you think one is wrong, open an issue.

## Review process

Every pull request is reviewed for correctness, security, cross-platform
behaviour, performance, error handling, tests, documentation and licensing.
Reviews separate **blocking** points from **non-blocking** suggestions;
non-blocking suggestions become follow-up issues. Pull requests are merged with
*squash* once checks pass and CI is green. Contributors are credited in the
changelog and in the README.

The first workflow run for a new contributor needs approval from the
maintainer; this is a GitHub safety feature and may take a little time.

## Licence

By contributing you agree that your contribution is licensed under the
[MIT licence](LICENSE) of the project.
