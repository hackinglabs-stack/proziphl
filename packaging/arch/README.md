# Arch Linux packaging

- `PKGBUILD` builds the **tagged release** from source: it downloads
  `v$pkgver.tar.gz` from GitHub, checks its SHA-256, builds with
  `cargo build --frozen --release`, runs the test suite in `check()` and
  installs the binary, the desktop file, the icon, `LICENSE` and the
  third-party licence files (collected by `packaging/notices.py`).
- `.SRCINFO` is required by the AUR. Regenerate it after every change to the
  PKGBUILD with `makepkg --printsrcinfo > .SRCINFO`;
  `packaging/build-arch.sh` fails if the two disagree.
- `packaging/build-arch.sh` builds the same PKGBUILD from the **current
  checkout** (it swaps the source for a tarball of the working tree). CI runs
  it in an `archlinux:base-devel` container and then
  `packaging/test-arch.sh` (install with `pacman`, start once under Xvfb,
  remove).

The windowing and OpenGL libraries in `depends` are loaded at run time with
`dlopen`, so `namcap` reports them as "may not be needed"; they are needed.

## Updating for a release

1. Bump `pkgver` together with `version` in `Cargo.toml` (build-arch.sh
   fails if they differ) and reset `pkgrel=1`.
2. After the `v$pkgver` tag exists on GitHub, set `sha256sums` to the
   SHA-256 of `https://github.com/hackinglabs-stack/proziphl/archive/refs/tags/v$pkgver.tar.gz`
   (`updpkgsums` does this) and regenerate `.SRCINFO`.
3. Check with `makepkg -f` and `namcap`.

The package is not published in the AUR yet: that needs an AUR account and
SSH key held by the project owner.
