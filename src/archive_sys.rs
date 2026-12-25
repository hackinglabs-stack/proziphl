use std::ffi::{c_char, c_int, c_long, c_uint, c_void};

#[repr(C)]
pub struct Archive {
    _private: [u8; 0],
}
#[repr(C)]
pub struct Entry {
    _private: [u8; 0],
}

#[cfg(any(windows, target_os = "macos"))]
pub type Mode = u16;
#[cfg(not(any(windows, target_os = "macos")))]
pub type Mode = c_uint;

pub const OK: c_int = 0;
pub const EOF: c_int = 1;
pub const WARN: c_int = -20;
pub const MODE_FILE: Mode = 0o100000;
pub const MODE_DIR: Mode = 0o040000;
pub const FORMAT_MASK: c_int = 0xff0000;
pub const FORMAT_RAW: c_int = 0x090000;
pub const FORMAT_ZIP: c_int = 0x050000;
pub const FORMAT_7Z: c_int = 0x0e0000;

#[link(name = "archive")]
unsafe extern "C" {
    pub fn archive_read_new() -> *mut Archive;
    pub fn archive_read_support_format_all(a: *mut Archive) -> c_int;
    pub fn archive_read_support_format_raw(a: *mut Archive) -> c_int;
    pub fn archive_read_support_filter_gzip(a: *mut Archive) -> c_int;
    pub fn archive_read_support_filter_bzip2(a: *mut Archive) -> c_int;
    pub fn archive_read_support_filter_lz4(a: *mut Archive) -> c_int;
    pub fn archive_read_support_filter_lzma(a: *mut Archive) -> c_int;
    pub fn archive_read_support_filter_xz(a: *mut Archive) -> c_int;
    pub fn archive_read_support_filter_zstd(a: *mut Archive) -> c_int;
    pub fn archive_read_support_filter_compress(a: *mut Archive) -> c_int;
    #[cfg(not(windows))]
    pub fn archive_read_open_filename(a: *mut Archive, path: *const c_char, block: usize) -> c_int;
    #[cfg(windows)]
    pub fn archive_read_open_filename_w(a: *mut Archive, path: *const u16, block: usize) -> c_int;
    pub fn archive_read_add_passphrase(a: *mut Archive, password: *const c_char) -> c_int;
    pub fn archive_read_next_header(a: *mut Archive, entry: *mut *mut Entry) -> c_int;
    pub fn archive_read_data(a: *mut Archive, bytes: *mut c_void, size: usize) -> isize;
    pub fn archive_read_data_skip(a: *mut Archive) -> c_int;
    pub fn archive_read_free(a: *mut Archive) -> c_int;

    pub fn archive_format(a: *mut Archive) -> c_int;
    pub fn archive_format_name(a: *mut Archive) -> *const c_char;
    pub fn archive_filter_code(a: *mut Archive, index: c_int) -> c_int;
    pub fn archive_error_string(a: *mut Archive) -> *const c_char;

    pub fn archive_write_new() -> *mut Archive;
    pub fn archive_write_set_format_zip(a: *mut Archive) -> c_int;
    pub fn archive_write_set_format_7zip(a: *mut Archive) -> c_int;
    pub fn archive_write_set_format_option(
        a: *mut Archive,
        module: *const c_char,
        option: *const c_char,
        value: *const c_char,
    ) -> c_int;
    pub fn archive_write_set_passphrase(a: *mut Archive, password: *const c_char) -> c_int;
    #[cfg(not(windows))]
    pub fn archive_write_open_filename(a: *mut Archive, path: *const c_char) -> c_int;
    #[cfg(windows)]
    pub fn archive_write_open_filename_w(a: *mut Archive, path: *const u16) -> c_int;
    pub fn archive_write_header(a: *mut Archive, entry: *mut Entry) -> c_int;
    pub fn archive_write_data(a: *mut Archive, bytes: *const c_void, size: usize) -> isize;
    pub fn archive_write_finish_entry(a: *mut Archive) -> c_int;
    pub fn archive_write_close(a: *mut Archive) -> c_int;
    pub fn archive_write_free(a: *mut Archive) -> c_int;

    pub fn archive_entry_new() -> *mut Entry;
    pub fn archive_entry_free(entry: *mut Entry);
    pub fn archive_entry_pathname_utf8(entry: *mut Entry) -> *const c_char;
    pub fn archive_entry_pathname(entry: *mut Entry) -> *const c_char;
    pub fn archive_entry_hardlink(entry: *mut Entry) -> *const c_char;
    pub fn archive_entry_filetype(entry: *mut Entry) -> Mode;
    pub fn archive_entry_size(entry: *mut Entry) -> i64;
    pub fn archive_entry_mtime(entry: *mut Entry) -> i64;
    pub fn archive_entry_is_encrypted(entry: *mut Entry) -> c_int;
    pub fn archive_entry_set_pathname_utf8(entry: *mut Entry, path: *const c_char);
    pub fn archive_entry_set_filetype(entry: *mut Entry, mode: c_uint);
    pub fn archive_entry_set_perm(entry: *mut Entry, mode: Mode);
    pub fn archive_entry_set_size(entry: *mut Entry, size: i64);
    pub fn archive_entry_set_mtime(entry: *mut Entry, seconds: i64, nanos: c_long);
}

unsafe extern "C" {
    pub fn setlocale(category: c_int, locale: *const c_char) -> *const c_char;
}

// Writers for the formats ProZipHL only reads, used by the tests to build
// small fixtures (including hostile ones) at run time.
#[cfg(test)]
#[link(name = "archive")]
unsafe extern "C" {
    pub fn archive_write_set_format_pax_restricted(a: *mut Archive) -> c_int;
    pub fn archive_write_set_format_cpio_newc(a: *mut Archive) -> c_int;
    pub fn archive_write_set_format_iso9660(a: *mut Archive) -> c_int;
    pub fn archive_write_set_format_ar_svr4(a: *mut Archive) -> c_int;
    pub fn archive_write_set_format_raw(a: *mut Archive) -> c_int;
    pub fn archive_write_add_filter_gzip(a: *mut Archive) -> c_int;
    pub fn archive_write_add_filter_bzip2(a: *mut Archive) -> c_int;
    pub fn archive_write_add_filter_xz(a: *mut Archive) -> c_int;
    pub fn archive_write_add_filter_zstd(a: *mut Archive) -> c_int;
    pub fn archive_entry_set_symlink_utf8(entry: *mut Entry, target: *const c_char);
    pub fn archive_entry_set_hardlink_utf8(entry: *mut Entry, target: *const c_char);
}
