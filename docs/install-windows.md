# Installing ProZipHL on Windows 10 and 11

*Leggi in italiano: [install-windows.it.md](install-windows.it.md)*

> **Status — please read first.** The Windows build is new. It is built and
> tested automatically on GitHub's `windows-latest` runner (Windows Server):
> unit tests, a silent install, one start of the program and a silent
> uninstall. It has **not yet been verified on real Windows 10 or Windows 11
> machines**. Reports are very welcome: use the
> [test report form](https://github.com/hackinglabs-stack/proziphl/issues/new/choose).
>
> The installer and the program are **not code-signed**.

## Requirements

- Windows 11 (or Windows 10) 64-bit, x64 processor. Windows on ARM is not
  supported yet.
- No administrator rights: ProZipHL is installed for the current user only.
- A graphics driver with OpenGL 2.0 or newer (any normal desktop or laptop
  driver has it).

## Which file to download

There are two Windows packages. Both contain the same program.

| File | Use it when |
| --- | --- |
| `ProZipHL-<version>-Setup-Windows-x64.exe` | You want a normal installation with a Start menu entry and an uninstaller. |
| `ProZipHL-<version>-Portable-Windows-x64.zip` | You want to run ProZipHL from a folder or a USB stick without installing it. |

Where to get them:

- **Releases** — the [Releases](https://github.com/hackinglabs-stack/proziphl/releases)
  page. Version 1.0.1 is the first release with the Windows files; 1.0.0 has
  only the Debian package.
- **Test builds** — every CI run on `main` builds both files. Open the
  [CI workflow](https://github.com/hackinglabs-stack/proziphl/actions/workflows/ci.yml),
  choose a green run and download the `proziphl-windows` artifact (you need to
  be signed in to GitHub). It is a ZIP that contains the installer, the
  portable ZIP and a screenshot taken during the test.

## Install with the installer

1. Run `ProZipHL-<version>-Setup-Windows-x64.exe`.
2. **Microsoft Defender SmartScreen** probably shows *"Windows protected your
   PC"*, because the installer is not signed and is new. If you downloaded it
   from this repository, click **More info**, then **Run anyway**.
3. Choose the installer language (Italiano or English).
4. Accept the MIT licence.
5. Choose the components:
   - **ProZipHL** (required) — program and Start menu shortcut;
   - **Offer ProZipHL in "Open with" for archives** — on by default;
   - **File Explorer context menu and "Send to"** — on by default;
   - **Desktop shortcut** — optional, off by default.

   Untick what you do not want. Running the installer again (for example for
   an update) applies the new choice: an unticked option is removed.
6. Keep the proposed folder, `%LOCALAPPDATA%\Programs\ProZipHL`, or choose
   another one, then click **Install**.
7. At the end you can start ProZipHL immediately.

The installer writes only:

- the program folder (`ProZipHL.exe`, the libarchive DLLs, the `Licenze`
  folder with the third-party licences, the uninstaller
  `Rimuovi-ProZipHL.exe`);
- `ProZipHL.lnk` in your Start menu and, if you chose it, on your desktop;
- the uninstall entry under
  `HKCU\Software\Microsoft\Windows\CurrentVersion\Uninstall\ProZipHL` and the
  chosen installer language under `HKCU\Software\Hacking Labs\ProZipHL`;
- if you kept the options, only under `HKCU\Software\Classes` (your user,
  never the whole machine): the `ProZipHL.Archive` type and the
  `Applications\ProZipHL.exe` entry, a `ProZipHL.Archive` value in each
  archive extension's `OpenWithProgids` list, the context-menu entries under
  `SystemFileAssociations\.<extension>\shell`, and the two *Send to* shortcuts.

It does not install services, scheduled tasks or update checks, and it
**never changes the default program** of a file type: Windows 10 and 11 leave
that choice to you (right-click an archive → **Open with** → **Choose another
app** → ProZipHL → **Always**).

### What the Explorer integration adds

| Where | Entry | What it does |
| --- | --- | --- |
| Right-click an archive (ZIP, 7Z, RAR, TAR, GZ, BZ2, XZ, ZST, LZ4, CAB, CPIO, LZH/LHA, ARJ and the TAR short forms) | **Open with ProZipHL** | Opens the archive in ProZipHL. |
| Same | **Extract here into a new folder (ProZipHL)** | Extracts everything into a new folder named after the archive, next to it, with the same protections as the normal extraction (no writes outside that folder, decompression-bomb limits) and **without replacing** files that already exist there; then shows the archive. If the archive is password-protected, ProZipHL asks for the password. |
| Same | **Extract to... (ProZipHL)** | Opens the archive with the extraction window already shown: choose the destination folder, whether to create a subfolder named after the archive, whether to keep the folder structure and what to do with files that already exist (*Skip* is the default). Nothing is written until you press **Estrai** (*Extract*). |
| Right-click files or folders → **Send to** | **New archive with ProZipHL** | Opens ProZipHL on *New archive* with every selected item already added. |
| Right-click files or folders → **Send to** | **Compress to ZIP (ProZipHL)** | Creates a ZIP of every selected item at once, next to them (named after the item, or after the folder for several items; " (2)", " (3)"... is added instead of replacing an existing file), then shows it. |
| **Open with** list of every extension ProZipHL opens | **ProZipHL** | Lets you choose ProZipHL for that file type. |

On Windows 11 the context-menu entries are in the classic menu: right-click,
then **Show more options** (or Shift + right-click). Selecting several
archives and choosing an entry opens one ProZipHL window per archive.
Documents and packages that are ZIP files inside (EPUB, JAR, APK, DEB, RPM)
and ISO images get only the *Open with* entry, not the context menu.

The same actions are available from a command prompt:

```bat
ProZipHL.exe archive.zip
ProZipHL.exe --extract-here archive.zip
ProZipHL.exe --extract-to archive.zip
ProZipHL.exe --compress file1.txt folder2
```

### Update

Run the installer of the new version. It installs into the folder of the
existing installation. Close ProZipHL first: the installer stops with a message
if the program is running.

### Silent installation (IT administrators)

```bat
ProZipHL-<version>-Setup-Windows-x64.exe /S
ProZipHL-<version>-Setup-Windows-x64.exe /S /D=C:\Tools\ProZipHL
```

`/D=` must be the last argument and must not be quoted, even if the path
contains spaces. A silent installation uses the Windows display language if
it is Italian or English (Italian otherwise; the CI runner, in English, gets
English), adds the *Open with*,
context-menu and *Send to* entries and does not create the desktop shortcut.

## Uninstall

- **Settings → Apps → Installed apps → ProZipHL → Uninstall**, or
- run `Rimuovi-ProZipHL.exe` in the installation folder (`/S` for a silent
  uninstall).

The uninstaller removes the files it installed, the shortcuts and the registry
entries, including the *Open with*, context-menu and *Send to* entries. It
removes only ProZipHL's own values: other programs' entries and your default
program for each file type are left as they are. Files you saved yourself in the installation folder are kept, and in
that case the folder is kept too. Archives and extracted files elsewhere are
never touched.

## Portable version

1. Right-click the ZIP → **Properties** → if there is an **Unblock** box at the
   bottom, tick it and click **OK**. This avoids a SmartScreen warning for each
   file.
2. Extract the ZIP (right-click → **Extract All…**).
3. Run `ProZipHL\ProZipHL.exe`.

Keep `ProZipHL.exe` and the `.dll` files together in the same folder. The
portable version writes nothing to the registry; to remove it, delete the
folder.

## Known limitations on Windows

- The *Open with*, context-menu and *Send to* entries are tested in CI on
  Windows Server (registry entries, the exact commands, *Extract to…* and *Extract here* on a
  ZIP with an accented name, clean removal) but **not yet clicked in File
  Explorer on real Windows 10 or 11 machines**. Feedback is welcome.
- The context menu uses classic entries, so on Windows 11 it is under
  **Show more options**; a modern Windows 11 top-level entry needs a signed
  package and is not planned for now.
- The user interface is in Italian only; English is planned.
- Not signed: SmartScreen warnings are expected until the association has a
  code-signing certificate.
- See the [format support table](../README.md#format-support): formats marked
  "via libarchive" are not yet covered by automated tests.

## Building the Windows packages yourself

Both files are written to `dist/` by `packaging/build-windows.sh`.

**On Windows, with [MSYS2](https://www.msys2.org/)** (in the *MSYS2 MINGW64*
shell, with [rustup](https://rustup.rs/) installed on Windows and on `PATH`):

```bash
pacman -S --needed mingw-w64-x86_64-gcc mingw-w64-x86_64-binutils \
  mingw-w64-x86_64-libarchive mingw-w64-x86_64-nsis mingw-w64-x86_64-python
rustup toolchain install stable-x86_64-pc-windows-gnu
rustup default stable-x86_64-pc-windows-gnu
MINGW_OBJDUMP=objdump MINGW_WINDRES=windres packaging/build-windows.sh
```

**On Linux** (cross-compilation), with MinGW-w64, NSIS, Python 3 and the
MSYS2 `mingw-w64-x86_64-libarchive` package and its dependencies extracted
into a folder (for example `$HOME/mingw64`):

```bash
sudo apt install gcc-mingw-w64-x86-64 nsis python3
rustup target add x86_64-pc-windows-gnu
MINGW_PREFIX=$HOME/mingw64 packaging/build-windows.sh
```

The CI job `Windows (tests, installer, portable ZIP)` in
`.github/workflows/ci.yml` is the reference for these steps.
