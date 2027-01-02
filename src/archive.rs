use crate::archive_sys as lib;
use std::collections::BTreeSet;
use std::ffi::{CStr, CString};
use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::ops::RangeInclusive;
use std::path::{Path, PathBuf};
use std::ptr::{self, NonNull};
use std::sync::Once;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::UNIX_EPOCH;

type Result<T> = io::Result<T>;
const BLOCK: usize = 64 * 1024;
pub const DEFAULT_LEVEL: u8 = 5;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Format {
    Zip,
    SevenZip,
}

impl Format {
    pub fn extension(self) -> &'static str {
        match self {
            Self::Zip => "zip",
            Self::SevenZip => "7z",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Zip => "ZIP",
            Self::SevenZip => "7Z",
        }
    }

    fn from_code(code: i32) -> Option<Self> {
        match code & lib::FORMAT_MASK {
            lib::FORMAT_ZIP => Some(Self::Zip),
            lib::FORMAT_7Z => Some(Self::SevenZip),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    File,
    Directory,
    Other,
}

#[derive(Clone)]
pub struct Item {
    pub index: usize,
    pub name: String,
    pub bytes: u64,
    pub kind: Kind,
    pub encrypted: bool,
    modified: i64,
}

pub struct Listing {
    pub items: Vec<Item>,
    pub format: String,
    pub writable: Option<Format>,
    pub encrypted: bool,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Conflict {
    Skip,
    Replace,
}

#[derive(Clone)]
pub struct ExtractOptions {
    pub destination: PathBuf,
    pub subfolder: bool,
    pub keep_folders: bool,
    pub conflict: Conflict,
    pub limits: Limits,
}

impl ExtractOptions {
    /// The safe defaults used by "Extract here": a new subfolder named after
    /// the archive, next to it, keeping the folder structure, never replacing
    /// existing files and with the default resource limits.
    pub fn next_to(archive: &Path) -> Self {
        let destination = archive
            .parent()
            .filter(|path| !path.as_os_str().is_empty())
            .unwrap_or(Path::new("."))
            .to_path_buf();
        Self::inside(destination)
    }

    /// The same safe defaults, with the new subfolder created inside
    /// `destination` instead.
    pub fn inside(destination: PathBuf) -> Self {
        Self {
            destination,
            subfolder: true,
            keep_folders: true,
            conflict: Conflict::Skip,
            limits: Limits::default(),
        }
    }
}

/// Resource caps applied while extracting, to stop decompression bombs from
/// exhausting disk space or memory. Sizes are counted on the bytes actually
/// produced by the decoder, never on the sizes declared in entry headers,
/// which a hostile archive can forge.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Limits {
    /// Maximum number of entries read from the archive (also bounds the
    /// memory used by the listing).
    pub max_entries: usize,
    /// Maximum number of bytes written to disk by one extraction.
    pub max_total_bytes: u64,
    /// Maximum ratio between the bytes written and the archive file size...
    pub max_ratio: u64,
    /// ...enforced only once more than this many bytes have been written, so
    /// that small, highly compressible archives are never rejected.
    pub ratio_grace_bytes: u64,
    /// Free space, in bytes, that extraction always leaves on the destination
    /// volume. Checked before each file (against its declared size) and
    /// periodically while writing (against the space actually left).
    pub min_free_bytes: u64,
}

pub const DEFAULT_MAX_ENTRIES: usize = 1_000_000;
pub const DEFAULT_MIN_FREE_BYTES: u64 = 256 << 20;
/// How many bytes may be written between two free-space checks.
const SPACE_CHECK_INTERVAL: u64 = 32 << 20;

impl Default for Limits {
    fn default() -> Self {
        Self {
            max_entries: DEFAULT_MAX_ENTRIES,
            max_total_bytes: 1 << 40,
            max_ratio: 10_000,
            ratio_grace_bytes: 1 << 30,
            min_free_bytes: DEFAULT_MIN_FREE_BYTES,
        }
    }
}

const MIB: u64 = 1 << 20;
const GIB: u64 = 1 << 30;

impl Limits {
    /// Values the user may choose for the extracted-size cap, in GiB.
    /// The upper bound keeps the cap meaningful; it never reaches "no limit".
    pub const TOTAL_GIB: RangeInclusive<u64> = 1..=64 * 1024;
    /// Values the user may choose for the compression-ratio cap.
    pub const RATIO: RangeInclusive<u64> = 100..=1_000_000;
    /// Values the user may choose for the entry-count cap. The upper bound
    /// also bounds the memory used by the listing.
    pub const ENTRIES: RangeInclusive<usize> = 1_000..=10_000_000;
    /// Values the user may choose for the free-space reserve, in MiB.
    pub const RESERVE_MIB: RangeInclusive<u64> = 0..=1024 * 1024;

    /// These limits with every user-adjustable value brought inside its
    /// allowed range, so that no choice made in the interface can turn a
    /// protection off. `ratio_grace_bytes` is not user-adjustable and keeps
    /// its default.
    pub fn bounded(self) -> Self {
        let clamp = |value: u64, unit: u64, range: &RangeInclusive<u64>| {
            (value / unit).clamp(*range.start(), *range.end()) * unit
        };
        Self {
            max_entries: self
                .max_entries
                .clamp(*Self::ENTRIES.start(), *Self::ENTRIES.end()),
            max_total_bytes: clamp(self.max_total_bytes, GIB, &Self::TOTAL_GIB),
            max_ratio: self
                .max_ratio
                .clamp(*Self::RATIO.start(), *Self::RATIO.end()),
            ratio_grace_bytes: Self::default().ratio_grace_bytes,
            min_free_bytes: clamp(self.min_free_bytes, MIB, &Self::RESERVE_MIB),
        }
    }

    /// The extracted-size cap in whole GiB, as shown in the interface.
    pub fn total_gib(&self) -> u64 {
        self.max_total_bytes / GIB
    }

    pub fn set_total_gib(&mut self, gib: u64) {
        self.max_total_bytes = gib.saturating_mul(GIB);
    }

    /// The free-space reserve in whole MiB, as shown in the interface.
    pub fn reserve_mib(&self) -> u64 {
        self.min_free_bytes / MIB
    }

    pub fn set_reserve_mib(&mut self, mib: u64) {
        self.min_free_bytes = mib.saturating_mul(MIB);
    }
}

/// Running count of the bytes written by one extraction, checked against
/// [`Limits`] after every decoded block.
struct Budget {
    limits: Limits,
    archive_bytes: u64,
    written: u64,
    /// Directory whose volume receives the extracted files.
    root: PathBuf,
    /// Reports the free space of a volume; [`available_space`] outside tests.
    probe: fn(&Path) -> Option<u64>,
    /// Bytes written since the last free-space check.
    unchecked: u64,
}

impl Budget {
    fn charge(&mut self, bytes: u64) -> Result<()> {
        self.written = self.written.saturating_add(bytes);
        if self.written > self.limits.max_total_bytes {
            return Err(limit_exceeded(format!(
                "Estrazione interrotta: superato il limite di {} byte estratti.",
                self.limits.max_total_bytes
            )));
        }
        if self.written > self.limits.ratio_grace_bytes
            && self.written / self.archive_bytes.max(1) > self.limits.max_ratio
        {
            return Err(limit_exceeded(format!(
                "Estrazione interrotta: rapporto di compressione superiore a {}:1 \
                 (possibile decompression bomb).",
                self.limits.max_ratio
            )));
        }
        self.unchecked = self.unchecked.saturating_add(bytes);
        if self.unchecked >= SPACE_CHECK_INTERVAL {
            self.ensure_space(0)?;
        }
        Ok(())
    }

    /// Fails if writing `upcoming` more bytes would leave less than
    /// [`Limits::min_free_bytes`] free on the destination volume. When the
    /// free space cannot be determined the check is skipped.
    fn ensure_space(&mut self, upcoming: u64) -> Result<()> {
        self.unchecked = 0;
        match (self.probe)(&self.root) {
            Some(available) => check_space(available, upcoming, self.limits.min_free_bytes),
            None => Ok(()),
        }
    }
}

fn check_space(available: u64, upcoming: u64, reserve: u64) -> Result<()> {
    if available.saturating_sub(upcoming) >= reserve && available >= upcoming {
        return Ok(());
    }
    Err(io::Error::new(
        io::ErrorKind::StorageFull,
        format!(
            "Estrazione interrotta: spazio su disco insufficiente \
             (liberi {} MiB, da scrivere {} MiB, riserva {} MiB).",
            available >> 20,
            upcoming.div_ceil(1 << 20),
            reserve.div_ceil(1 << 20)
        ),
    ))
}

/// Free space available to the current user on the volume holding `path`,
/// or `None` when the platform does not report it.
#[cfg(unix)]
pub fn available_space(path: &Path) -> Option<u64> {
    let path = native_path(path).ok()?;
    let mut stats = std::mem::MaybeUninit::<libc::statvfs>::uninit();
    // SAFETY: `path` is NUL-terminated and `stats` is a valid out pointer.
    if unsafe { libc::statvfs(path.as_ptr(), stats.as_mut_ptr()) } != 0 {
        return None;
    }
    // SAFETY: statvfs returned 0, so it initialised `stats`.
    let stats = unsafe { stats.assume_init() };
    #[allow(clippy::useless_conversion)]
    let (blocks, size) = (u64::from(stats.f_bavail), u64::from(stats.f_frsize));
    Some(blocks.saturating_mul(size))
}

#[cfg(windows)]
pub fn available_space(path: &Path) -> Option<u64> {
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetDiskFreeSpaceExW(
            directory: *const u16,
            available: *mut u64,
            total: *mut u64,
            free: *mut u64,
        ) -> i32;
    }
    let path = native_path(path).ok()?;
    let mut available = 0u64;
    // SAFETY: `path` is NUL-terminated UTF-16; null pointers are allowed for
    // the totals we do not need.
    let done = unsafe {
        GetDiskFreeSpaceExW(
            path.as_ptr(),
            &mut available,
            ptr::null_mut(),
            ptr::null_mut(),
        )
    };
    (done != 0).then_some(available)
}

#[cfg(not(any(unix, windows)))]
pub fn available_space(_path: &Path) -> Option<u64> {
    None
}

fn limit_exceeded(message: String) -> io::Error {
    io::Error::new(io::ErrorKind::QuotaExceeded, message)
}

#[derive(Debug, Default)]
pub struct Extraction {
    pub written: usize,
    pub skipped: usize,
    /// The folder the entries were extracted into (the destination, or the
    /// subfolder created in it).
    pub folder: PathBuf,
}

#[cfg(target_os = "linux")]
const LC_CTYPE: std::ffi::c_int = 0;
#[cfg(not(target_os = "linux"))]
const LC_CTYPE: std::ffi::c_int = 2;

/// Sets the character-classification locale that libarchive uses to convert
/// entry names. Entry names are always exchanged with libarchive as UTF-8, so
/// on Unix a UTF-8 `LC_CTYPE` is required: under the "C"/POSIX locale the 7Z
/// writer silently drops non-ASCII names, and the 7Z and ZIP readers reject
/// them.
///
/// Call it from the main thread while no archive work runs (`setlocale` is
/// not thread-safe): once at start-up and again after the window has been
/// created, because winit's X11 back-end resets `LC_CTYPE` from the
/// environment (to "C" when no UTF-8 locale is configured).
pub fn init() {
    #[cfg(unix)]
    unsafe {
        let current = string_at(lib::setlocale(LC_CTYPE, ptr::null()));
        if current.as_deref().is_some_and(is_utf8_locale) {
            return;
        }
    }
    unsafe {
        let chosen = string_at(lib::setlocale(LC_CTYPE, c"".as_ptr()));
        #[cfg(unix)]
        if !chosen.as_deref().is_some_and(is_utf8_locale) {
            for fallback in [c"C.UTF-8", c"C.utf8", c"en_US.UTF-8", c"UTF-8"] {
                if string_at(lib::setlocale(LC_CTYPE, fallback.as_ptr()))
                    .is_some_and(|name| is_utf8_locale(&name))
                {
                    break;
                }
            }
        }
        #[cfg(not(unix))]
        let _ = chosen;
    }
}

/// Runs [`init`] once, for callers (such as the tests) that never call it.
fn init_once() {
    static INIT: Once = Once::new();
    INIT.call_once(init);
}

#[cfg(any(unix, test))]
fn is_utf8_locale(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    lower.contains("utf-8") || lower.contains("utf8")
}

fn invalid(message: impl Into<String>) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message.into())
}

fn library_error(archive: *mut lib::Archive) -> io::Error {
    let details = string_at(unsafe { lib::archive_error_string(archive) })
        .unwrap_or_else(|| "Formato o dati non leggibili".to_owned());
    let lower = details.to_ascii_lowercase();
    if lower.contains("passphrase") || lower.contains("password") {
        return io::Error::new(
            io::ErrorKind::PermissionDenied,
            "Password mancante o errata.",
        );
    }
    invalid(details)
}

fn check(archive: *mut lib::Archive, code: i32) -> Result<()> {
    if code < lib::OK {
        return Err(library_error(archive));
    }
    Ok(())
}

fn string_at(address: *const std::ffi::c_char) -> Option<String> {
    if address.is_null() {
        return None;
    }
    Some(
        unsafe { CStr::from_ptr(address) }
            .to_string_lossy()
            .into_owned(),
    )
}

fn c_string(string: &str) -> Result<CString> {
    CString::new(string).map_err(|_| invalid("Il testo contiene un carattere non valido."))
}

#[cfg(not(windows))]
fn native_path(path: &Path) -> Result<CString> {
    use std::os::unix::ffi::OsStrExt;
    CString::new(path.as_os_str().as_bytes()).map_err(|_| invalid("Percorso non valido."))
}

#[cfg(windows)]
fn native_path(path: &Path) -> Result<Vec<u16>> {
    use std::os::windows::ffi::OsStrExt;
    let mut name: Vec<_> = path.as_os_str().encode_wide().collect();
    if name.contains(&0) {
        return Err(invalid("Percorso non valido."));
    }
    name.push(0);
    Ok(name)
}

struct Reader {
    handle: NonNull<lib::Archive>,
    index: usize,
    max_entries: usize,
    raw_name: String,
}

impl Reader {
    fn open(path: &Path, password: &str) -> Result<Self> {
        init_once();
        let handle = NonNull::new(unsafe { lib::archive_read_new() })
            .ok_or_else(|| invalid("Impossibile inizializzare la lettura."))?;
        let reader = Self {
            handle,
            index: 0,
            max_entries: DEFAULT_MAX_ENTRIES,
            raw_name: path
                .file_stem()
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned(),
        };
        let a = handle.as_ptr();
        unsafe {
            check(a, lib::archive_read_support_format_all(a))?;
            check(a, lib::archive_read_support_format_raw(a))?;
            check(a, lib::archive_read_support_filter_gzip(a))?;
            check(a, lib::archive_read_support_filter_bzip2(a))?;
            check(a, lib::archive_read_support_filter_lz4(a))?;
            check(a, lib::archive_read_support_filter_lzma(a))?;
            check(a, lib::archive_read_support_filter_xz(a))?;
            check(a, lib::archive_read_support_filter_zstd(a))?;
            check(a, lib::archive_read_support_filter_compress(a))?;
            if !password.is_empty() {
                check(
                    a,
                    lib::archive_read_add_passphrase(a, c_string(password)?.as_ptr()),
                )?;
            }
            let name = native_path(path)?;
            #[cfg(not(windows))]
            let result = lib::archive_read_open_filename(a, name.as_ptr(), BLOCK);
            #[cfg(windows)]
            let result = lib::archive_read_open_filename_w(a, name.as_ptr(), BLOCK);
            check(a, result)?;
        }
        Ok(reader)
    }

    fn next(&mut self) -> Result<Option<Item>> {
        let a = self.handle.as_ptr();
        let mut entry = ptr::null_mut();
        let result = unsafe { lib::archive_read_next_header(a, &mut entry) };
        if result == lib::EOF {
            return Ok(None);
        }
        if self.index >= self.max_entries {
            return Err(limit_exceeded(format!(
                "L'archivio contiene più di {} voci: lettura interrotta.",
                self.max_entries
            )));
        }
        if result != lib::WARN || entry.is_null() {
            check(a, result)?;
        }
        if entry.is_null() {
            return Err(invalid("Voce dell'archivio non leggibile."));
        }
        let raw = self.code() == lib::FORMAT_RAW;
        if raw && unsafe { lib::archive_filter_code(a, 0) } == 0 {
            return Err(invalid(
                "Il file selezionato non è un archivio riconosciuto.",
            ));
        }

        let kind = match unsafe { lib::archive_entry_filetype(entry) } {
            lib::MODE_FILE if unsafe { lib::archive_entry_hardlink(entry).is_null() } => Kind::File,
            lib::MODE_DIR => Kind::Directory,
            _ => Kind::Other,
        };
        let name = if raw {
            self.raw_name.clone()
        } else {
            string_at(unsafe { lib::archive_entry_pathname_utf8(entry) })
                .or_else(|| string_at(unsafe { lib::archive_entry_pathname(entry) }))
                .ok_or_else(|| invalid("Nome della voce non leggibile."))?
        };
        let item = Item {
            index: self.index,
            name,
            bytes: unsafe { lib::archive_entry_size(entry) }.max(0) as u64,
            kind,
            encrypted: unsafe { lib::archive_entry_is_encrypted(entry) } > 0,
            modified: unsafe { lib::archive_entry_mtime(entry) },
        };
        self.index += 1;
        Ok(Some(item))
    }

    fn code(&self) -> i32 {
        unsafe { lib::archive_format(self.handle.as_ptr()) }
    }

    fn skip(&mut self) -> Result<()> {
        let a = self.handle.as_ptr();
        check(a, unsafe { lib::archive_read_data_skip(a) })
    }

    fn read_chunk(&mut self, buffer: &mut [u8]) -> Result<usize> {
        let a = self.handle.as_ptr();
        let bytes = unsafe { lib::archive_read_data(a, buffer.as_mut_ptr().cast(), buffer.len()) };
        if bytes < 0 {
            return Err(library_error(a));
        }
        Ok(bytes as usize)
    }

    fn read_to(&mut self, target: &mut impl Write) -> Result<()> {
        let mut buffer = vec![0; BLOCK];
        loop {
            let bytes = self.read_chunk(&mut buffer)?;
            if bytes == 0 {
                return Ok(());
            }
            target.write_all(&buffer[..bytes])?;
        }
    }
}

impl Drop for Reader {
    fn drop(&mut self) {
        unsafe { lib::archive_read_free(self.handle.as_ptr()) };
    }
}

struct WriteEntry(NonNull<lib::Entry>);

impl Drop for WriteEntry {
    fn drop(&mut self) {
        unsafe { lib::archive_entry_free(self.0.as_ptr()) };
    }
}

struct Writer(NonNull<lib::Archive>);

impl Writer {
    fn open(path: &Path, format: Format, level: u8, password: &str) -> Result<Self> {
        init_once();
        if format != Format::Zip && !password.is_empty() {
            return Err(invalid(
                "La creazione con password è disponibile per gli archivi ZIP.",
            ));
        }
        let level = c_string(&level.to_string())?;
        let writer = Self(
            NonNull::new(unsafe { lib::archive_write_new() })
                .ok_or_else(|| invalid("Impossibile inizializzare la scrittura."))?,
        );
        let a = writer.0.as_ptr();
        let module = match format {
            Format::Zip => c"zip",
            Format::SevenZip => c"7zip",
        };
        unsafe {
            let result = match format {
                Format::Zip => lib::archive_write_set_format_zip(a),
                Format::SevenZip => lib::archive_write_set_format_7zip(a),
            };
            check(a, result)?;
            check(
                a,
                lib::archive_write_set_format_option(
                    a,
                    module.as_ptr(),
                    c"compression-level".as_ptr(),
                    level.as_ptr(),
                ),
            )?;
            if format == Format::Zip {
                // Store entry names as UTF-8 and set the ZIP "names are
                // UTF-8" flag. Without this libarchive writes names in the
                // current locale's charset, which on Windows is the ANSI
                // code page, so other programs showed accented names
                // garbled.
                check(
                    a,
                    lib::archive_write_set_format_option(
                        a,
                        module.as_ptr(),
                        c"hdrcharset".as_ptr(),
                        c"UTF-8".as_ptr(),
                    ),
                )?;
            }
            if !password.is_empty() {
                check(
                    a,
                    lib::archive_write_set_passphrase(a, c_string(password)?.as_ptr()),
                )?;
                check(
                    a,
                    lib::archive_write_set_format_option(
                        a,
                        module.as_ptr(),
                        c"encryption".as_ptr(),
                        c"aes256".as_ptr(),
                    ),
                )?;
            }
            let name = native_path(path)?;
            #[cfg(not(windows))]
            let result = lib::archive_write_open_filename(a, name.as_ptr());
            #[cfg(windows)]
            let result = lib::archive_write_open_filename_w(a, name.as_ptr());
            check(a, result)?;
        }
        Ok(writer)
    }

    fn header(&mut self, name: &str, kind: Kind, size: u64, modified: i64) -> Result<()> {
        let entry = WriteEntry(
            NonNull::new(unsafe { lib::archive_entry_new() })
                .ok_or_else(|| invalid("Impossibile preparare una voce."))?,
        );
        let raw = entry.0.as_ptr();
        let a = self.0.as_ptr();
        let name = c_string(name)?;
        let size = i64::try_from(size).map_err(|_| invalid("File troppo grande."))?;
        let directory = kind == Kind::Directory;
        unsafe {
            lib::archive_entry_set_pathname_utf8(raw, name.as_ptr());
            // `Mode` is `u16` on Windows and macOS, so the conversion is only
            // a no-op on the other targets.
            #[allow(clippy::useless_conversion)]
            lib::archive_entry_set_filetype(
                raw,
                if directory {
                    lib::MODE_DIR
                } else {
                    lib::MODE_FILE
                }
                .into(),
            );
            lib::archive_entry_set_perm(raw, if directory { 0o755 } else { 0o644 });
            lib::archive_entry_set_size(raw, if directory { 0 } else { size });
            lib::archive_entry_set_mtime(raw, modified, 0);
            check(a, lib::archive_write_header(a, raw))
        }
    }

    fn entry_done(&mut self) -> Result<()> {
        let a = self.0.as_ptr();
        check(a, unsafe { lib::archive_write_finish_entry(a) })
    }

    fn finish(self) -> Result<()> {
        let a = self.0.as_ptr();
        check(a, unsafe { lib::archive_write_close(a) })
    }
}

impl Drop for Writer {
    fn drop(&mut self) {
        unsafe { lib::archive_write_free(self.0.as_ptr()) };
    }
}

impl Write for Writer {
    fn write(&mut self, bytes: &[u8]) -> Result<usize> {
        let a = self.0.as_ptr();
        let written = unsafe { lib::archive_write_data(a, bytes.as_ptr().cast(), bytes.len()) };
        if written < 0 {
            return Err(library_error(a));
        }
        Ok(written as usize)
    }

    fn flush(&mut self) -> Result<()> {
        Ok(())
    }
}

struct Staging(PathBuf);

impl Staging {
    fn new(parent: &Path) -> Result<(Self, File)> {
        static SEQUENCE: AtomicU64 = AtomicU64::new(0);
        loop {
            let number = SEQUENCE.fetch_add(1, Ordering::Relaxed);
            let name = parent.join(format!(".proziphl-{}-{number}.tmp", std::process::id()));
            match OpenOptions::new().write(true).create_new(true).open(&name) {
                Ok(file) => return Ok((Self(name), file)),
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
                Err(error) => return Err(error),
            }
        }
    }

    fn commit(&self, destination: &Path, replace: bool) -> Result<()> {
        if replace {
            fs::rename(&self.0, destination)
        } else {
            fs::hard_link(&self.0, destination)
        }
    }
}

impl Drop for Staging {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
    }
}

pub fn list(path: &Path, password: &str) -> Result<Listing> {
    let mut reader = Reader::open(path, password)?;
    let mut items = Vec::new();
    while let Some(item) = reader.next()? {
        if item.name != "." && item.name != "./" {
            items.push(item);
        }
        reader.skip()?;
    }
    let code = reader.code();
    let format = match Format::from_code(code) {
        Some(known) => known.label().to_owned(),
        None if code == lib::FORMAT_RAW => "Flusso compresso".to_owned(),
        None => string_at(unsafe { lib::archive_format_name(reader.handle.as_ptr()) })
            .unwrap_or_else(|| "Archivio".to_owned()),
    };
    Ok(Listing {
        encrypted: items.iter().any(|entry| entry.encrypted),
        items,
        writable: Format::from_code(code),
        format,
    })
}

pub fn verify(path: &Path, password: &str) -> Result<usize> {
    let mut reader = Reader::open(path, password)?;
    let mut count = 0;
    while let Some(item) = reader.next()? {
        if item.kind == Kind::File {
            reader.read_to(&mut io::sink())?;
            count += 1;
        }
    }
    Ok(count)
}

pub fn preview(path: &Path, password: &str, index: usize) -> Result<String> {
    const LIMIT: usize = 256 * 1024;
    let mut reader = Reader::open(path, password)?;
    while let Some(item) = reader.next()? {
        if item.index != index {
            reader.skip()?;
            continue;
        }
        if item.kind != Kind::File {
            break;
        }
        let mut buffer = vec![0; BLOCK];
        let mut sample = Vec::new();
        loop {
            let remaining = (LIMIT + 1 - sample.len()).min(buffer.len());
            if remaining == 0 {
                break;
            }
            let bytes = reader.read_chunk(&mut buffer[..remaining])?;
            if bytes == 0 {
                break;
            }
            sample.extend_from_slice(&buffer[..bytes]);
        }
        let truncated = sample.len() > LIMIT;
        sample.truncate(LIMIT);
        if truncated {
            // The preview limit can cut through a multi-byte UTF-8 character.
            if let Err(error) = std::str::from_utf8(&sample)
                && error.error_len().is_none()
            {
                sample.truncate(error.valid_up_to());
            }
        }
        let text = std::str::from_utf8(&sample)
            .map_err(|_| invalid("L'anteprima è disponibile per i documenti di testo UTF-8."))?;
        if text
            .chars()
            .any(|character| character.is_control() && !matches!(character, '\t' | '\r' | '\n'))
        {
            return Err(invalid(
                "L'anteprima è disponibile per i documenti di testo.",
            ));
        }
        let mut text = text.trim_start_matches('\u{feff}').to_owned();
        if truncated {
            text.push_str("\n\n… anteprima parziale");
        }
        return Ok(text);
    }
    Err(invalid("File non trovato nell'archivio."))
}

fn safe_relative(name: &str) -> Option<PathBuf> {
    let mut path = PathBuf::new();
    if name.starts_with(['/', '\\']) {
        return None;
    }
    for part in name.split(['/', '\\']) {
        if part.is_empty() || part == "." {
            continue;
        }
        let stem = part
            .split('.')
            .next()
            .unwrap_or("")
            .trim_end()
            .to_ascii_uppercase();
        let reserved = matches!(stem.as_str(), "CON" | "NUL" | "PRN" | "AUX")
            || (["COM", "LPT"].iter().any(|prefix| stem.starts_with(prefix))
                && stem[3..].chars().count() == 1
                && stem[3..]
                    .chars()
                    .all(|c| matches!(c, '1'..='9' | '¹' | '²' | '³')));
        if reserved
            || part.ends_with(['.', ' '])
            || part
                .chars()
                .any(|c| c.is_control() || "<>:\"|?*".contains(c))
        {
            return None;
        }
        path.push(part);
    }
    (!path.as_os_str().is_empty()).then_some(path)
}

fn ensure_directory(path: &Path) -> Result<()> {
    match fs::create_dir(path) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {
            if fs::symlink_metadata(path)?.is_dir() {
                Ok(())
            } else {
                Err(invalid(format!(
                    "Destinazione non utilizzabile: {}",
                    path.display()
                )))
            }
        }
        Err(error) => Err(error),
    }
}

fn output_path(root: &Path, relative: &Path, directory: bool) -> Result<PathBuf> {
    let mut path = root.to_path_buf();
    let mut parts = relative.components().peekable();
    while let Some(part) = parts.next() {
        path.push(part.as_os_str());
        if directory || parts.peek().is_some() {
            ensure_directory(&path)?;
        }
    }
    Ok(path)
}

pub fn extract(
    path: &Path,
    password: &str,
    selection: Option<&BTreeSet<usize>>,
    options: &ExtractOptions,
) -> Result<Extraction> {
    let mut reader = Reader::open(path, password)?;
    reader.max_entries = options.limits.max_entries;
    let source = fs::canonicalize(path)?;
    let mut budget = Budget {
        limits: options.limits,
        archive_bytes: fs::metadata(&source)?.len(),
        written: 0,
        root: PathBuf::new(),
        probe: available_space,
        unchecked: 0,
    };
    let mut buffer = vec![0; BLOCK];
    let mut root = fs::canonicalize(&options.destination)?;
    budget.root.clone_from(&root);
    if options.subfolder {
        let stem = path.file_stem().unwrap_or_default().to_string_lossy();
        let folder = safe_relative(&stem).filter(|p| p.components().count() == 1);
        root.push(folder.unwrap_or_else(|| PathBuf::from("Archivio estratto")));
        ensure_directory(&root)?;
    }
    let mut summary = Extraction {
        folder: root.clone(),
        ..Extraction::default()
    };
    while let Some(item) = reader.next()? {
        if selection.is_some_and(|items| !items.contains(&item.index)) {
            reader.skip()?;
            continue;
        }
        if matches!(item.name.as_str(), "." | "./") {
            reader.skip()?;
            continue;
        }
        let Some(mut relative) = safe_relative(&item.name) else {
            summary.skipped += 1;
            reader.skip()?;
            continue;
        };
        if item.kind == Kind::Other || (item.kind == Kind::Directory && !options.keep_folders) {
            summary.skipped += usize::from(item.kind == Kind::Other);
            reader.skip()?;
            continue;
        }
        if !options.keep_folders {
            relative = PathBuf::from(relative.file_name().unwrap_or_default());
        }
        let directory = item.kind == Kind::Directory;
        let output = output_path(&root, &relative, directory)?;
        if directory {
            reader.skip()?;
            continue;
        }
        match fs::symlink_metadata(&output) {
            Ok(meta)
                if options.conflict == Conflict::Skip
                    || !meta.is_file()
                    || fs::canonicalize(&output).is_ok_and(|candidate| candidate == source) =>
            {
                summary.skipped += 1;
                reader.skip()?;
                continue;
            }
            Ok(_) => {}
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(error) => return Err(error),
        }
        let parent = output
            .parent()
            .ok_or_else(|| invalid("Destinazione non valida."))?;
        budget.ensure_space(item.bytes)?;
        let (staging, mut file) = Staging::new(parent)?;
        loop {
            let bytes = reader.read_chunk(&mut buffer)?;
            if bytes == 0 {
                break;
            }
            budget.charge(bytes as u64)?;
            file.write_all(&buffer[..bytes])?;
        }
        file.flush()?;
        drop(file);
        match staging.commit(&output, options.conflict == Conflict::Replace) {
            Ok(()) => summary.written += 1,
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => summary.skipped += 1,
            Err(error) => return Err(error),
        }
    }
    Ok(summary)
}

struct Input {
    path: PathBuf,
    name: String,
    kind: Kind,
    bytes: u64,
    modified: i64,
}

fn collect(path: PathBuf, name: String, items: &mut Vec<Input>) -> Result<()> {
    let metadata = fs::symlink_metadata(&path)?;
    let kind = if metadata.is_file() {
        Kind::File
    } else if metadata.is_dir() {
        Kind::Directory
    } else {
        return Err(invalid(format!(
            "Il percorso contiene un collegamento o file speciale: {}",
            path.display()
        )));
    };
    let modified = metadata
        .modified()
        .ok()
        .and_then(|time| time.duration_since(UNIX_EPOCH).ok())
        .map_or(0, |time| time.as_secs() as i64);

    items.push(Input {
        path: path.clone(),
        name: name.clone(),
        kind,
        bytes: metadata.len(),
        modified,
    });
    if kind == Kind::Directory {
        let mut children = fs::read_dir(path)?.collect::<Result<Vec<_>>>()?;
        children.sort_unstable_by_key(|child| child.file_name());
        for child in children {
            let child_name = child.file_name();
            let child_name = child_name
                .to_str()
                .ok_or_else(|| invalid("Nome di file non rappresentabile in UTF-8."))?;
            collect(child.path(), format!("{name}/{child_name}"), items)?;
        }
    }
    Ok(())
}

fn collect_all(paths: &[PathBuf]) -> Result<Vec<Input>> {
    let mut items = Vec::new();
    for path in paths {
        let name = path
            .file_name()
            .and_then(|name| name.to_str())
            .ok_or_else(|| invalid("Il percorso selezionato non ha un nome utilizzabile."))?;
        collect(path.clone(), name.to_owned(), &mut items)?;
    }
    let mut names = BTreeSet::new();
    for input in &items {
        if safe_relative(&input.name).is_none() || input.name.contains('\\') {
            return Err(invalid(format!(
                "Nome non valido per un archivio: {}",
                input.name
            )));
        }
        if !names.insert(&input.name) {
            return Err(invalid(format!(
                "Due elementi hanno lo stesso nome: {}",
                input.name
            )));
        }
    }
    Ok(items)
}

fn add_inputs(writer: &mut Writer, items: &[Input]) -> Result<()> {
    for input in items {
        writer.header(&input.name, input.kind, input.bytes, input.modified)?;
        if input.kind == Kind::File {
            let written = io::copy(&mut File::open(&input.path)?, writer)?;
            if written != input.bytes {
                return Err(invalid(format!(
                    "Il file è cambiato durante la compressione: {}",
                    input.name
                )));
            }
        }
        writer.entry_done()?;
    }
    Ok(())
}

fn make_staging(destination: &Path) -> Result<Staging> {
    let parent = destination
        .parent()
        .filter(|path| !path.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let (staging, file) = Staging::new(parent)?;
    drop(file);
    Ok(staging)
}

pub fn create(
    sources: &[PathBuf],
    destination: &Path,
    format: Format,
    level: u8,
    password: &str,
) -> Result<()> {
    if sources.is_empty() {
        return Err(invalid("Aggiungi almeno un file o una cartella."));
    }
    let inputs = collect_all(sources)?;
    let staging = make_staging(destination)?;
    let mut writer = Writer::open(&staging.0, format, level, password)?;
    add_inputs(&mut writer, &inputs)?;
    writer.finish()?;
    staging.commit(destination, false).map_err(|error| {
        if error.kind() == io::ErrorKind::AlreadyExists {
            invalid("Esiste già un file con questo nome. Scegli un altro nome.")
        } else {
            error
        }
    })
}

/// The file that "Compress to ZIP" creates for these files and folders: in
/// the folder of the first item, named after that item when there is only
/// one (a file without its extension, or a folder), otherwise after the
/// folder that contains it, with " (2)", " (3)"... added when the name is
/// taken, so that no existing file (or link) is ever replaced.
pub fn zip_next_to(sources: &[PathBuf]) -> Result<PathBuf> {
    let first = sources
        .first()
        .ok_or_else(|| invalid("Aggiungi almeno un file o una cartella."))?;
    let folder = first
        .parent()
        .filter(|path| !path.as_os_str().is_empty())
        .unwrap_or(Path::new("."))
        .to_path_buf();
    let name = |path: &Path| -> Option<std::ffi::OsString> {
        let name = path.file_name()?;
        let stem = path.file_stem().filter(|stem| !stem.is_empty());
        let is_dir = fs::metadata(path).is_ok_and(|meta| meta.is_dir());
        Some(match stem {
            Some(stem) if !is_dir => stem.to_owned(),
            _ => name.to_owned(),
        })
    };
    let base = if sources.len() == 1 {
        name(first)
    } else {
        fs::canonicalize(&folder)
            .ok()
            .and_then(|path| path.file_name().map(|name| name.to_owned()))
    }
    .filter(|name| !name.is_empty())
    .unwrap_or_else(|| "Archivio".into());
    for number in 1..=1000u32 {
        let mut filename = base.clone();
        if number > 1 {
            filename.push(format!(" ({number})"));
        }
        filename.push(".zip");
        let candidate = folder.join(filename);
        match fs::symlink_metadata(&candidate) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(candidate),
            Err(error) => return Err(error),
            Ok(_) => {}
        }
    }
    Err(invalid(
        "Troppi archivi con lo stesso nome in questa cartella.",
    ))
}

pub fn edit(
    path: &Path,
    format: Format,
    encrypted: bool,
    password: &str,
    add: &[PathBuf],
    remove: &BTreeSet<usize>,
) -> Result<()> {
    if encrypted && password.is_empty() {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "Inserisci la password dell'archivio.",
        ));
    }
    let inputs = collect_all(add)?;
    let canonical = fs::canonicalize(path)?;
    if inputs
        .iter()
        .any(|input| fs::canonicalize(&input.path).is_ok_and(|candidate| candidate == canonical))
    {
        return Err(invalid("Un archivio non può contenere se stesso."));
    }
    if !fs::symlink_metadata(path)?.is_file() {
        return Err(invalid(
            "Per modificare l'archivio, apri il file di destinazione direttamente.",
        ));
    }
    let staging = make_staging(path)?;
    let mut reader = Reader::open(path, password)?;
    let mut writer = Writer::open(
        &staging.0,
        format,
        DEFAULT_LEVEL,
        if encrypted { password } else { "" },
    )?;
    let new_names: BTreeSet<_> = inputs.iter().map(|input| input.name.as_str()).collect();
    while let Some(item) = reader.next()? {
        if remove.contains(&item.index) || matches!(item.name.as_str(), "." | "./") {
            reader.skip()?;
            continue;
        }
        let name = item.name.trim_end_matches('/').trim_start_matches("./");
        if new_names.contains(name) {
            return Err(invalid(format!(
                "L'archivio contiene già una voce con questo nome: {name}."
            )));
        }
        if item.kind == Kind::Other || safe_relative(name).is_none() {
            return Err(invalid(
                "L'archivio contiene voci speciali o percorsi non modificabili.",
            ));
        }
        writer.header(name, item.kind, item.bytes, item.modified)?;
        if item.kind == Kind::File {
            reader.read_to(&mut writer)?;
        }
        writer.entry_done()?;
    }
    drop(reader);
    add_inputs(&mut writer, &inputs)?;
    writer.finish()?;
    staging.commit(path, true)
}

#[cfg(test)]
mod tests {
    use super::*;

    mod formats;

    #[test]
    fn archive_paths_stay_inside_destination() {
        for name in [
            "../outside",
            "a/../../outside",
            "/absolute",
            "C:\\absolute",
            "\\\\server\\path",
            "C:relative",
            "file:stream",
            "folder/CON.txt",
            "a/.. /other",
            "LPT¹.txt",
        ] {
            assert!(safe_relative(name).is_none(), "{name}");
        }
        assert_eq!(
            safe_relative("./folder/è.txt"),
            Some(PathBuf::from("folder/è.txt"))
        );
    }

    #[test]
    fn round_trip_edit_and_extract_locally() {
        let scratch = std::env::temp_dir().join(format!("proziphl-test-{}", std::process::id()));
        fs::create_dir(&scratch).unwrap();
        struct Clean(PathBuf);
        impl Drop for Clean {
            fn drop(&mut self) {
                let _ = fs::remove_dir_all(&self.0);
            }
        }
        let _scratch = Clean(scratch.clone());
        let input = scratch.join("cartella");
        fs::create_dir(&input).unwrap();
        fs::write(input.join("è.txt"), "Prova di compressione").unwrap();
        fs::create_dir(input.join("vuota")).unwrap();
        let other = scratch.join("altro.txt");
        fs::write(&other, "Secondo file").unwrap();
        let uncompressed = scratch.join("esportati");
        fs::create_dir(&uncompressed).unwrap();

        for (format, password) in [(Format::Zip, "prova123"), (Format::SevenZip, "")] {
            let path = scratch.join(format!("prova.{}", format.extension()));
            create(std::slice::from_ref(&input), &path, format, 5, password).unwrap();
            let listing = list(&path, "").unwrap();
            assert!(listing.writable == Some(format));
            let file = listing
                .items
                .iter()
                .find(|item| item.name == "cartella/è.txt")
                .unwrap();
            assert_eq!(file.encrypted, !password.is_empty());
            if !password.is_empty() {
                assert!(verify(&path, "errata").is_err());
            }
            assert_eq!(
                preview(&path, password, file.index).unwrap(),
                "Prova di compressione"
            );
            assert_eq!(verify(&path, password).unwrap(), 1);
            edit(
                &path,
                format,
                listing.encrypted,
                password,
                std::slice::from_ref(&other),
                &BTreeSet::new(),
            )
            .unwrap();
            let options = ExtractOptions {
                destination: uncompressed.clone(),
                subfolder: false,
                keep_folders: true,
                conflict: Conflict::Replace,
                limits: Limits::default(),
            };
            assert_eq!(extract(&path, password, None, &options).unwrap().written, 2);
            assert_eq!(
                fs::read_to_string(uncompressed.join("cartella/è.txt")).unwrap(),
                "Prova di compressione"
            );
            assert!(uncompressed.join("cartella/vuota").is_dir());
            assert_eq!(
                fs::read_to_string(uncompressed.join("altro.txt")).unwrap(),
                "Secondo file"
            );
            let index = list(&path, password)
                .unwrap()
                .items
                .into_iter()
                .find(|item| item.name == "altro.txt")
                .unwrap()
                .index;
            edit(
                &path,
                format,
                listing.encrypted,
                password,
                &[],
                &[index].into(),
            )
            .unwrap();
            assert_eq!(verify(&path, password).unwrap(), 1);
        }
    }

    struct Scratch(PathBuf);

    impl Scratch {
        fn new(label: &str) -> Self {
            static NEXT: AtomicU64 = AtomicU64::new(0);
            let path = std::env::temp_dir().join(format!(
                "proziphl-{label}-{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            fs::create_dir_all(&path).unwrap();
            Self(path)
        }
    }

    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    /// Writes an archive whose entry names are taken verbatim, bypassing the
    /// validation done by `create`, to simulate a hostile archive.
    fn hostile_zip(path: &Path, entries: &[(&str, &str)]) {
        let mut writer = Writer::open(path, Format::Zip, 5, "").unwrap();
        for (name, body) in entries {
            writer
                .header(name, Kind::File, body.len() as u64, 0)
                .unwrap();
            writer.write_all(body.as_bytes()).unwrap();
            writer.entry_done().unwrap();
        }
        writer.finish().unwrap();
    }

    fn options(destination: &Path, conflict: Conflict) -> ExtractOptions {
        ExtractOptions {
            destination: destination.to_path_buf(),
            subfolder: false,
            keep_folders: true,
            conflict,
            limits: Limits::default(),
        }
    }

    #[cfg(unix)]
    #[test]
    fn init_selects_a_utf8_character_locale() {
        // Regression: under LANG=C the 7Z writer dropped non-ASCII names.
        init();
        let current = string_at(unsafe { lib::setlocale(LC_CTYPE, ptr::null()) });
        assert!(
            current.as_deref().is_some_and(is_utf8_locale),
            "LC_CTYPE is {current:?}"
        );
    }

    /// Regression: winit's X11 back-end resets `LC_CTYPE` from the
    /// environment after start-up ("C" in a session without a UTF-8 locale),
    /// which made ZIP archives with non-ASCII names unreadable in the GUI.
    /// `init` must restore a UTF-8 locale. The test body runs in a child
    /// process under `LC_ALL=C`, because the locale is shared by the whole
    /// process and the other tests run in parallel.
    #[cfg(unix)]
    #[test]
    fn init_restores_a_utf8_locale_after_a_reset() {
        const CHILD: &str = "PROZIPHL_LOCALE_RESET_CHILD";
        if std::env::var_os(CHILD).is_none() {
            let output = std::process::Command::new(std::env::current_exe().unwrap())
                .args([
                    "--exact",
                    "archive::tests::init_restores_a_utf8_locale_after_a_reset",
                    "--test-threads=1",
                    "--nocapture",
                ])
                .env(CHILD, "1")
                .env("LC_ALL", "C")
                .env("LANG", "C")
                .output()
                .unwrap();
            let log = String::from_utf8_lossy(&output.stdout);
            assert!(output.status.success(), "{log}");
            assert!(log.contains("1 passed"), "the child ran no test: {log}");
            return;
        }

        let scratch = Scratch::new("reset");
        let input = scratch.0.join("perché");
        fs::create_dir(&input).unwrap();
        fs::write(input.join("città è.txt"), "ciao").unwrap();
        let zip = scratch.0.join("nomi.zip");
        let seven = scratch.0.join("nomi.7z");
        init_once();
        create(std::slice::from_ref(&input), &zip, Format::Zip, 5, "").unwrap();

        // What winit does when it creates its X11 event loop.
        let reset = string_at(unsafe { lib::setlocale(LC_CTYPE, c"".as_ptr()) });
        assert!(!reset.as_deref().is_some_and(is_utf8_locale), "{reset:?}");

        init();
        let current = string_at(unsafe { lib::setlocale(LC_CTYPE, ptr::null()) });
        assert!(
            current.as_deref().is_some_and(is_utf8_locale),
            "LC_CTYPE is {current:?}"
        );
        create(
            std::slice::from_ref(&input),
            &seven,
            Format::SevenZip,
            5,
            "",
        )
        .unwrap();
        for path in [&zip, &seven] {
            let names: Vec<_> = list(path, "")
                .unwrap()
                .items
                .into_iter()
                .map(|item| item.name)
                .collect();
            assert!(
                names.iter().any(|name| name == "perché/città è.txt"),
                "{}: {names:?}",
                path.display()
            );
        }
    }

    #[test]
    fn utf8_locale_names_are_recognised() {
        for name in ["C.UTF-8", "C.utf8", "it_IT.UTF-8", "UTF-8"] {
            assert!(is_utf8_locale(name), "{name}");
        }
        for name in ["C", "POSIX", "it_IT.ISO-8859-1"] {
            assert!(!is_utf8_locale(name), "{name}");
        }
    }

    #[test]
    fn non_ascii_names_survive_seven_zip_round_trip() {
        let scratch = Scratch::new("utf8");
        let input = scratch.0.join("perché");
        fs::create_dir(&input).unwrap();
        fs::write(input.join("città è.txt"), "ciao").unwrap();
        let path = scratch.0.join("nomi.7z");
        create(std::slice::from_ref(&input), &path, Format::SevenZip, 5, "").unwrap();
        let names: Vec<_> = list(&path, "")
            .unwrap()
            .items
            .into_iter()
            .map(|item| item.name)
            .collect();
        assert!(
            names.iter().any(|name| name == "perché/città è.txt"),
            "{names:?}"
        );
    }

    #[test]
    fn hostile_entry_names_never_escape_the_destination() {
        let scratch = Scratch::new("zipslip");
        let archive = scratch.0.join("hostile.zip");
        hostile_zip(
            &archive,
            &[
                ("../escaped.txt", "evil"),
                ("inner/../../escaped2.txt", "evil"),
                ("..\\escaped3.txt", "evil"),
                ("safe/ok.txt", "fine"),
            ],
        );
        let destination = scratch.0.join("out");
        fs::create_dir(&destination).unwrap();
        let summary = extract(
            &archive,
            "",
            None,
            &options(&destination, Conflict::Replace),
        )
        .unwrap();
        assert_eq!(summary.written, 1);
        assert_eq!(summary.skipped, 3);
        assert_eq!(
            fs::read_to_string(destination.join("safe/ok.txt")).unwrap(),
            "fine"
        );
        for name in ["escaped.txt", "escaped2.txt", "escaped3.txt"] {
            assert!(!scratch.0.join(name).exists(), "{name} escaped");
        }
    }

    /// ZIP names must be UTF-8 with the UTF-8 flag (general-purpose bit 11)
    /// on every platform, so that other programs read them correctly; on
    /// Windows libarchive otherwise used the ANSI code page.
    #[test]
    fn zip_entry_names_are_utf8_with_the_utf8_flag() {
        let scratch =
            std::env::temp_dir().join(format!("proziphl-zip-utf8-{}", std::process::id()));
        let _ = fs::remove_dir_all(&scratch);
        fs::create_dir_all(&scratch).unwrap();
        let input = scratch.join("città è.txt");
        fs::write(&input, "ciao").unwrap();
        for password in ["", "prova123"] {
            let zip = scratch.join(format!("prova-{}.zip", password.len()));
            create(std::slice::from_ref(&input), &zip, Format::Zip, 5, password).unwrap();
            let bytes = fs::read(&zip).unwrap();
            assert_eq!(&bytes[..4], b"PK\x03\x04");
            let flags = u16::from_le_bytes([bytes[6], bytes[7]]);
            assert_ne!(flags & 0x0800, 0, "UTF-8 flag missing ({password:?})");
            let length = usize::from(u16::from_le_bytes([bytes[26], bytes[27]]));
            assert_eq!(
                &bytes[30..30 + length],
                "città è.txt".as_bytes(),
                "{password:?}"
            );
            let listing = list(&zip, "").unwrap();
            assert_eq!(listing.items[0].name, "città è.txt");
        }
        fs::remove_dir_all(&scratch).unwrap();
    }

    #[test]
    fn zip_next_to_names_the_archive_and_never_reuses_a_name() {
        let scratch =
            std::env::temp_dir().join(format!("proziphl-zip-name-{}", std::process::id()));
        let _ = fs::remove_dir_all(&scratch);
        fs::create_dir_all(scratch.join("Foto 2026")).unwrap();
        let report = scratch.join("relazione è.pdf");
        fs::write(&report, "pdf").unwrap();
        let dotted = scratch.join("Foto 2026").join("v1.2 finale");
        fs::create_dir(&dotted).unwrap();
        let hidden = scratch.join(".bashrc");
        fs::write(&hidden, "").unwrap();

        // One file: its name without the extension; one folder: its full
        // name, dots included.
        let name = |sources: &[PathBuf]| zip_next_to(sources).unwrap();
        assert_eq!(
            name(std::slice::from_ref(&report)),
            scratch.join("relazione è.zip")
        );
        assert_eq!(
            name(&[scratch.join("Foto 2026")]),
            scratch.join("Foto 2026.zip")
        );
        assert_eq!(
            name(std::slice::from_ref(&dotted)),
            scratch.join("Foto 2026").join("v1.2 finale.zip")
        );
        assert_eq!(name(&[hidden]), scratch.join(".bashrc.zip"));
        // Several items: the name of the folder that contains the first.
        let folder_name = scratch.file_name().unwrap().to_owned();
        let mut expected = folder_name.clone();
        expected.push(".zip");
        assert_eq!(
            name(&[report.clone(), scratch.join("Foto 2026")]),
            scratch.join(&expected)
        );
        assert!(zip_next_to(&[]).is_err());

        // Taken names (a file, a folder, a dangling link) are skipped.
        fs::write(scratch.join("relazione è.zip"), "").unwrap();
        fs::create_dir(scratch.join("relazione è (2).zip")).unwrap();
        #[cfg(unix)]
        std::os::unix::fs::symlink("missing", scratch.join("relazione è (3).zip")).unwrap();
        let next = name(std::slice::from_ref(&report));
        #[cfg(unix)]
        assert_eq!(next, scratch.join("relazione è (4).zip"));
        #[cfg(not(unix))]
        assert_eq!(next, scratch.join("relazione è (3).zip"));

        // The archive is created there and holds the selection.
        create(std::slice::from_ref(&report), &next, Format::Zip, 5, "").unwrap();
        let listing = list(&next, "").unwrap();
        let names: Vec<_> = listing
            .items
            .iter()
            .map(|item| item.name.as_str())
            .collect();
        assert_eq!(names, ["relazione è.pdf"]);
        assert_eq!(fs::read(scratch.join("relazione è.zip")).unwrap(), b"");
        fs::remove_dir_all(&scratch).unwrap();
    }

    #[test]
    fn skip_mode_never_overwrites_existing_files() {
        let scratch = Scratch::new("skip");
        let archive = scratch.0.join("a.zip");
        hostile_zip(&archive, &[("note.txt", "from archive")]);
        let destination = scratch.0.join("out");
        fs::create_dir(&destination).unwrap();
        fs::write(destination.join("note.txt"), "precious").unwrap();
        let summary = extract(&archive, "", None, &options(&destination, Conflict::Skip)).unwrap();
        assert_eq!((summary.written, summary.skipped), (0, 1));
        assert_eq!(
            fs::read_to_string(destination.join("note.txt")).unwrap(),
            "precious"
        );
        let summary = extract(
            &archive,
            "",
            None,
            &options(&destination, Conflict::Replace),
        )
        .unwrap();
        assert_eq!(summary.written, 1);
        assert_eq!(
            fs::read_to_string(destination.join("note.txt")).unwrap(),
            "from archive"
        );
    }

    #[test]
    fn extract_here_uses_a_new_subfolder_and_never_overwrites() {
        let scratch = Scratch::new("here");
        let archive = scratch.0.join("Foto è.zip");
        hostile_zip(
            &archive,
            &[("note.txt", "from archive"), ("../escape.txt", "evil")],
        );
        let options = ExtractOptions::next_to(&archive);
        assert_eq!(options.destination, scratch.0);
        assert!(options.subfolder && options.keep_folders);
        assert!(options.conflict == Conflict::Skip);
        assert_eq!(options.limits, Limits::default());

        let summary = extract(&archive, "", None, &options).unwrap();
        let folder = fs::canonicalize(&scratch.0).unwrap().join("Foto è");
        assert_eq!(summary.folder, folder);
        assert_eq!((summary.written, summary.skipped), (1, 1));
        assert!(!scratch.0.join("escape.txt").exists());
        fs::write(folder.join("note.txt"), "edited by the user").unwrap();

        // Running "Extract here" again must keep the user's changes.
        let summary = extract(&archive, "", None, &options).unwrap();
        assert_eq!((summary.written, summary.skipped), (0, 2));
        assert_eq!(
            fs::read_to_string(folder.join("note.txt")).unwrap(),
            "edited by the user"
        );

        // A bare file name extracts into the current directory, not "".
        assert_eq!(
            ExtractOptions::next_to(Path::new("a.zip")).destination,
            PathBuf::from(".")
        );
    }

    #[cfg(unix)]
    #[test]
    fn extraction_does_not_follow_symlinked_directories() {
        let scratch = Scratch::new("symlink");
        let outside = scratch.0.join("outside");
        fs::create_dir(&outside).unwrap();
        let destination = scratch.0.join("out");
        fs::create_dir(&destination).unwrap();
        std::os::unix::fs::symlink(&outside, destination.join("link")).unwrap();
        let archive = scratch.0.join("a.zip");
        hostile_zip(&archive, &[("link/planted.txt", "evil")]);
        assert!(
            extract(
                &archive,
                "",
                None,
                &options(&destination, Conflict::Replace)
            )
            .is_err()
        );
        assert!(!outside.join("planted.txt").exists());
    }

    fn leftover_staging_files(directory: &Path) -> Vec<String> {
        fs::read_dir(directory)
            .unwrap()
            .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
            .filter(|name| name.ends_with(".tmp"))
            .collect()
    }

    #[test]
    fn default_limits_allow_ordinary_archives() {
        let limits = Limits::default();
        assert_eq!(limits.max_entries, DEFAULT_MAX_ENTRIES);
        assert!(limits.max_total_bytes >= 1 << 40);
        assert!(limits.ratio_grace_bytes >= 1 << 30);
    }

    #[test]
    fn default_limits_are_inside_the_user_ranges() {
        let limits = Limits::default();
        assert_eq!(limits.bounded(), limits);
        assert!(Limits::TOTAL_GIB.contains(&limits.total_gib()));
        assert!(Limits::RATIO.contains(&limits.max_ratio));
        assert!(Limits::ENTRIES.contains(&limits.max_entries));
        assert!(Limits::RESERVE_MIB.contains(&limits.reserve_mib()));
    }

    #[test]
    fn user_limits_can_never_turn_a_protection_off() {
        let off = Limits {
            max_entries: usize::MAX,
            max_total_bytes: u64::MAX,
            max_ratio: u64::MAX,
            ratio_grace_bytes: u64::MAX,
            min_free_bytes: u64::MAX,
        }
        .bounded();
        assert_eq!(off.max_entries, *Limits::ENTRIES.end());
        assert_eq!(off.total_gib(), *Limits::TOTAL_GIB.end());
        assert_eq!(off.max_ratio, *Limits::RATIO.end());
        assert_eq!(off.ratio_grace_bytes, Limits::default().ratio_grace_bytes);
        assert_eq!(off.reserve_mib(), *Limits::RESERVE_MIB.end());

        let zero = Limits {
            max_entries: 0,
            max_total_bytes: 0,
            max_ratio: 0,
            ratio_grace_bytes: 0,
            min_free_bytes: 0,
        }
        .bounded();
        assert_eq!(zero.max_entries, *Limits::ENTRIES.start());
        assert_eq!(zero.max_total_bytes, 1 << 30);
        assert_eq!(zero.max_ratio, *Limits::RATIO.start());
        assert_eq!(zero.ratio_grace_bytes, Limits::default().ratio_grace_bytes);
        assert_eq!(zero.min_free_bytes, 0);

        let mut limits = Limits::default();
        limits.set_total_gib(u64::MAX);
        limits.set_reserve_mib(u64::MAX);
        assert_eq!(limits.max_total_bytes, u64::MAX);
        assert_eq!(limits.bounded().total_gib(), *Limits::TOTAL_GIB.end());
        assert_eq!(limits.bounded().reserve_mib(), *Limits::RESERVE_MIB.end());
        limits.set_total_gib(3);
        limits.set_reserve_mib(5);
        assert_eq!(limits.max_total_bytes, 3 << 30);
        assert_eq!(limits.min_free_bytes, 5 << 20);
    }

    #[test]
    fn extraction_stops_at_the_total_size_limit() {
        let scratch = Scratch::new("total");
        let archive = scratch.0.join("a.zip");
        hostile_zip(
            &archive,
            &[("small.txt", "1234"), ("big.txt", "0123456789abcdef")],
        );
        let destination = scratch.0.join("out");
        fs::create_dir(&destination).unwrap();
        let mut options = options(&destination, Conflict::Replace);
        options.limits.max_total_bytes = 10;
        let error = extract(&archive, "", None, &options).unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::QuotaExceeded);
        assert!(!destination.join("big.txt").exists());
        assert!(leftover_staging_files(&destination).is_empty());
    }

    #[test]
    fn extraction_stops_at_the_compression_ratio_limit() {
        let scratch = Scratch::new("ratio");
        let archive = scratch.0.join("bomb.zip");
        let zeros = "\0".repeat(4 << 20);
        hostile_zip(&archive, &[("zeros.bin", &zeros)]);
        let archive_bytes = fs::metadata(&archive).unwrap().len();
        assert!(
            archive_bytes * 100 < zeros.len() as u64,
            "fixture not compressed"
        );
        let destination = scratch.0.join("out");
        fs::create_dir(&destination).unwrap();
        let mut options = options(&destination, Conflict::Replace);
        options.limits.max_ratio = 10;
        options.limits.ratio_grace_bytes = 64 * 1024;
        let error = extract(&archive, "", None, &options).unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::QuotaExceeded);
        assert!(!destination.join("zeros.bin").exists());
        assert!(leftover_staging_files(&destination).is_empty());

        // Below the grace threshold the same ratio is accepted.
        options.limits.ratio_grace_bytes = zeros.len() as u64;
        let summary = extract(&archive, "", None, &options).unwrap();
        assert_eq!(summary.written, 1);
        assert_eq!(
            fs::metadata(destination.join("zeros.bin")).unwrap().len(),
            zeros.len() as u64
        );
    }

    #[test]
    fn extraction_stops_at_the_entry_count_limit() {
        let scratch = Scratch::new("entries");
        let archive = scratch.0.join("many.zip");
        hostile_zip(&archive, &[("1.txt", "a"), ("2.txt", "b"), ("3.txt", "c")]);
        let destination = scratch.0.join("out");
        fs::create_dir(&destination).unwrap();
        let mut options = options(&destination, Conflict::Replace);
        options.limits.max_entries = 2;
        let error = extract(&archive, "", None, &options).unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::QuotaExceeded);
        assert!(!destination.join("3.txt").exists());
        options.limits.max_entries = 3;
        assert_eq!(extract(&archive, "", None, &options).unwrap().written, 3);
    }

    #[test]
    fn free_space_is_reported_for_existing_directories() {
        let scratch = Scratch::new("space");
        if cfg!(any(unix, windows)) {
            assert!(available_space(&scratch.0).is_some_and(|bytes| bytes > 0));
        }
        assert_eq!(available_space(&scratch.0.join("missing")), None);
    }

    #[test]
    fn space_check_keeps_the_reserve_free() {
        const MIB: u64 = 1 << 20;
        assert!(check_space(100 * MIB, 50 * MIB, 50 * MIB).is_ok());
        assert!(check_space(100 * MIB, 0, 0).is_ok());
        let error = check_space(100 * MIB, 51 * MIB, 50 * MIB).unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::StorageFull);
        // A declared size larger than the free space fails even with no reserve.
        assert!(check_space(10 * MIB, 11 * MIB, 0).is_err());
        assert!(check_space(10 * MIB, u64::MAX, 0).is_err());
    }

    #[test]
    fn extraction_stops_before_eating_the_free_space_reserve() {
        let scratch = Scratch::new("reserve");
        let archive = scratch.0.join("a.zip");
        hostile_zip(&archive, &[("a.txt", "hello")]);
        let destination = scratch.0.join("out");
        fs::create_dir(&destination).unwrap();
        let mut options = options(&destination, Conflict::Replace);
        options.limits.min_free_bytes = u64::MAX;
        let result = extract(&archive, "", None, &options);
        if available_space(&destination).is_some() {
            assert_eq!(result.unwrap_err().kind(), io::ErrorKind::StorageFull);
            assert!(!destination.join("a.txt").exists());
            assert!(leftover_staging_files(&destination).is_empty());
        }
        options.limits.min_free_bytes = 0;
        assert_eq!(extract(&archive, "", None, &options).unwrap().written, 1);
    }

    #[test]
    fn free_space_is_rechecked_while_writing() {
        static FREE: AtomicU64 = AtomicU64::new(0);
        fn probe(_: &Path) -> Option<u64> {
            Some(FREE.load(Ordering::SeqCst))
        }
        let mut budget = Budget {
            limits: Limits {
                min_free_bytes: 100,
                ..Limits::default()
            },
            archive_bytes: u64::MAX,
            written: 0,
            root: PathBuf::new(),
            probe,
            unchecked: 0,
        };
        FREE.store(1 << 40, Ordering::SeqCst);
        budget.ensure_space(1 << 20).unwrap();
        budget.charge(SPACE_CHECK_INTERVAL - 1).unwrap();
        // The disk fills up (e.g. another program writes to it) mid-file.
        FREE.store(99, Ordering::SeqCst);
        // Not checked yet: the interval has not elapsed.
        budget.charge(0).unwrap();
        let error = budget.charge(1).unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::StorageFull);
    }

    /// Builds a single-member gzip stream using one stored deflate block.
    fn stored_gzip(data: &[u8]) -> Vec<u8> {
        let mut crc = !0u32;
        for byte in data {
            crc ^= u32::from(*byte);
            for _ in 0..8 {
                crc = (crc >> 1) ^ (0xEDB8_8320 & 0u32.wrapping_sub(crc & 1));
            }
        }
        let length = u16::try_from(data.len()).unwrap();
        let mut out = vec![0x1f, 0x8b, 8, 0, 0, 0, 0, 0, 0, 0xff, 1];
        out.extend_from_slice(&length.to_le_bytes());
        out.extend_from_slice(&(!length).to_le_bytes());
        out.extend_from_slice(data);
        out.extend_from_slice(&(!crc).to_le_bytes());
        out.extend_from_slice(&(data.len() as u32).to_le_bytes());
        out
    }

    #[test]
    fn limits_apply_to_decoded_bytes_when_the_size_is_unknown() {
        // A bare gzip stream declares no entry size; the budget must still be
        // enforced on the bytes the decoder actually produces.
        let scratch = Scratch::new("gzip");
        let archive = scratch.0.join("data.gz");
        fs::write(&archive, stored_gzip(&[7; 4096])).unwrap();
        let listing = list(&archive, "").unwrap();
        assert_eq!(listing.items.len(), 1);
        let destination = scratch.0.join("out");
        fs::create_dir(&destination).unwrap();
        let mut options = options(&destination, Conflict::Replace);
        options.limits.max_total_bytes = 100;
        let error = extract(&archive, "", None, &options).unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::QuotaExceeded);
        assert!(!destination.join("data").exists());
        assert!(leftover_staging_files(&destination).is_empty());
        options.limits.max_total_bytes = 4096;
        assert_eq!(extract(&archive, "", None, &options).unwrap().written, 1);
        assert_eq!(fs::read(destination.join("data")).unwrap(), vec![7; 4096]);
    }

    #[test]
    fn verify_reports_corrupted_zip_and_seven_zip_archives() {
        let scratch = Scratch::new("corrupt");

        let zip_path = scratch.0.join("intact.zip");
        let payload: String = (0..4096)
            .map(|i| char::from(b'a' + ((i * 7 + (i >> 3)) % 26) as u8))
            .collect();
        hostile_zip(&zip_path, &[("payload.txt", &payload)]);
        assert_eq!(verify(&zip_path, "").unwrap(), 1);

        let mut zip_bytes = fs::read(&zip_path).unwrap();
        assert_eq!(&zip_bytes[..4], b"PK\x03\x04", "local file header expected");
        let name_len = u16::from_le_bytes([zip_bytes[26], zip_bytes[27]]) as usize;
        let extra_len = u16::from_le_bytes([zip_bytes[28], zip_bytes[29]]) as usize;
        let data_start = 30 + name_len + extra_len;
        let cd_start = zip_bytes
            .windows(4)
            .position(|w| w == b"PK\x01\x02")
            .unwrap();
        let zip_mid = (data_start + cd_start) / 2;
        zip_bytes[zip_mid] ^= 0xff;
        fs::write(&zip_path, &zip_bytes).unwrap();
        assert!(verify(&zip_path, "").is_err());

        let input = scratch.0.join("payload.txt");
        fs::write(&input, &payload).unwrap();
        let seven_z_path = scratch.0.join("intact.7z");
        create(
            std::slice::from_ref(&input),
            &seven_z_path,
            Format::SevenZip,
            5,
            "",
        )
        .unwrap();
        assert_eq!(verify(&seven_z_path, "").unwrap(), 1);

        let mut seven_z_bytes = fs::read(&seven_z_path).unwrap();
        let seven_z_mid = seven_z_bytes.len() / 2;
        seven_z_bytes[seven_z_mid] ^= 0xff;
        fs::write(&seven_z_path, &seven_z_bytes).unwrap();
        assert!(verify(&seven_z_path, "").is_err());
    }
}
