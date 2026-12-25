//! Read, verify and extract tests for the formats that ProZipHL opens through
//! libarchive but cannot create, plus hostile TAR archives (the classic
//! carrier of path-traversal, symbolic-link and hard-link attacks).
//!
//! The fixtures are written at run time with libarchive's own writers, so no
//! binary file is committed and every byte of each fixture is visible here.

use super::*;
use std::ffi::c_int;

const MODE_LINK: lib::Mode = 0o120000;

enum Node<'a> {
    File(&'a str, &'a [u8]),
    Directory(&'a str),
    Symlink(&'a str, &'a str),
    Hardlink(&'a str, &'a str),
}

type Setter = unsafe extern "C" fn(*mut lib::Archive) -> c_int;

/// Writes `nodes` to `path` with the given libarchive format and filter.
/// Entry names are taken verbatim, so hostile names can be stored.
fn write_fixture(path: &Path, format: Setter, filter: Option<Setter>, nodes: &[Node]) {
    struct Handle(*mut lib::Archive);
    impl Drop for Handle {
        fn drop(&mut self) {
            unsafe { lib::archive_write_free(self.0) };
        }
    }
    // Non-ASCII names need the UTF-8 locale that ProZipHL itself sets.
    init_once();
    let handle = Handle(unsafe { lib::archive_write_new() });
    let a = handle.0;
    assert!(!a.is_null());
    unsafe {
        check(a, format(a)).unwrap();
        if let Some(filter) = filter {
            check(a, filter(a)).unwrap();
        }
        let name = native_path(path).unwrap();
        #[cfg(not(windows))]
        let result = lib::archive_write_open_filename(a, name.as_ptr());
        #[cfg(windows)]
        let result = lib::archive_write_open_filename_w(a, name.as_ptr());
        check(a, result).unwrap();
        for node in nodes {
            let entry = WriteEntry(NonNull::new(lib::archive_entry_new()).unwrap());
            let raw = entry.0.as_ptr();
            let (name, mode, body): (&str, lib::Mode, &[u8]) = match node {
                Node::File(name, body) => (name, lib::MODE_FILE, body),
                Node::Directory(name) => (name, lib::MODE_DIR, b""),
                Node::Symlink(name, target) => {
                    let target = CString::new(*target).unwrap();
                    lib::archive_entry_set_symlink_utf8(raw, target.as_ptr());
                    (name, MODE_LINK, b"")
                }
                Node::Hardlink(name, target) => {
                    let target = CString::new(*target).unwrap();
                    lib::archive_entry_set_hardlink_utf8(raw, target.as_ptr());
                    (name, lib::MODE_FILE, b"")
                }
            };
            let name = CString::new(name).unwrap();
            lib::archive_entry_set_pathname_utf8(raw, name.as_ptr());
            #[allow(clippy::useless_conversion)]
            lib::archive_entry_set_filetype(raw, mode.into());
            lib::archive_entry_set_perm(raw, if mode == lib::MODE_DIR { 0o755 } else { 0o644 });
            lib::archive_entry_set_size(raw, body.len() as i64);
            lib::archive_entry_set_mtime(raw, 1_700_000_000, 0);
            check(a, lib::archive_write_header(a, raw)).unwrap();
            if !body.is_empty() {
                let written = lib::archive_write_data(a, body.as_ptr().cast(), body.len());
                assert_eq!(written, body.len() as isize);
            }
            check(a, lib::archive_write_finish_entry(a)).unwrap();
        }
        check(a, lib::archive_write_close(a)).unwrap();
    }
}

fn names(path: &Path) -> Vec<String> {
    list(path, "")
        .unwrap()
        .items
        .into_iter()
        .map(|item| item.name.trim_end_matches('/').to_owned())
        .collect()
}

/// Lists, verifies and extracts `archive`, which must hold exactly `files`
/// (plus any directories), and checks every extracted byte.
fn check_read_only_archive(archive: &Path, files: &[(&str, &[u8])]) {
    let listing = list(archive, "").unwrap();
    assert!(
        listing.writable.is_none(),
        "{} is not modifiable",
        listing.format
    );
    assert!(!listing.encrypted);
    let listed = names(archive);
    for (name, body) in files {
        let item = listing
            .items
            .iter()
            .find(|item| item.name.trim_end_matches('/') == *name)
            .unwrap_or_else(|| panic!("{name} missing from {listed:?}"));
        assert!(item.kind == Kind::File, "{name} is not a file");
        if item.bytes != 0 {
            assert_eq!(item.bytes, body.len() as u64, "{name}");
        }
    }
    assert_eq!(verify(archive, "").unwrap(), files.len());

    let destination = archive.with_extension("out");
    fs::create_dir(&destination).unwrap();
    let summary = extract(archive, "", None, &options(&destination, Conflict::Skip)).unwrap();
    assert_eq!(summary.written, files.len());
    assert_eq!(summary.skipped, 0);
    for (name, body) in files {
        assert_eq!(fs::read(destination.join(name)).unwrap(), *body, "{name}");
    }
    assert!(leftover_staging_files(&destination).is_empty());
}

#[test]
fn single_compressed_streams_are_listed_verified_and_extracted() {
    let scratch = Scratch::new("streams");
    let body: Vec<u8> = (0..20_000u32).map(|i| (i * 31 % 251) as u8).collect();
    let filters: [(&str, Setter); 4] = [
        ("gz", lib::archive_write_add_filter_gzip),
        ("bz2", lib::archive_write_add_filter_bzip2),
        ("xz", lib::archive_write_add_filter_xz),
        ("zst", lib::archive_write_add_filter_zstd),
    ];
    for (extension, filter) in filters {
        let folder = scratch.0.join(extension);
        fs::create_dir(&folder).unwrap();
        let archive = folder.join(format!("notes.txt.{extension}"));
        write_fixture(
            &archive,
            lib::archive_write_set_format_raw,
            Some(filter),
            &[Node::File("notes.txt", &body)],
        );
        let listing = list(&archive, "").unwrap();
        assert_eq!(listing.format, "Flusso compresso", "{extension}");
        // The stream has no stored name: it is named after the file.
        assert_eq!(names(&archive), ["notes.txt"], "{extension}");
        check_read_only_archive(&archive, &[("notes.txt", &body)]);
    }
}

#[test]
fn cpio_archives_are_listed_verified_and_extracted() {
    let scratch = Scratch::new("cpio");
    let archive = scratch.0.join("sample.cpio");
    write_fixture(
        &archive,
        lib::archive_write_set_format_cpio_newc,
        None,
        &[
            Node::Directory("docs"),
            Node::File("docs/città.txt", "perché\n".as_bytes()),
            Node::File("readme.txt", b"hello\n"),
        ],
    );
    assert_eq!(names(&archive), ["docs", "docs/città.txt", "readme.txt"]);
    check_read_only_archive(
        &archive,
        &[
            ("docs/città.txt", "perché\n".as_bytes()),
            ("readme.txt", b"hello\n"),
        ],
    );
}

#[test]
fn iso9660_images_are_listed_verified_and_extracted() {
    // libarchive writes Rock Ridge and Joliet extensions by default, so long
    // lowercase and non-ASCII names survive the 8.3 ISO 9660 base names.
    let scratch = Scratch::new("iso");
    let archive = scratch.0.join("image.iso");
    let large: Vec<u8> = (0..70_000u32).map(|i| (i % 253) as u8).collect();
    write_fixture(
        &archive,
        lib::archive_write_set_format_iso9660,
        None,
        &[
            Node::Directory("documents"),
            Node::File("documents/a long file name.txt", b"iso\n"),
            Node::File("documents/perché.bin", &large),
        ],
    );
    let listed = names(&archive);
    assert!(
        listed.contains(&"documents/a long file name.txt".to_owned()),
        "{listed:?}"
    );
    assert!(
        listed.contains(&"documents/perché.bin".to_owned()),
        "{listed:?}"
    );
    assert_ne!(list(&archive, "").unwrap().format, "Flusso compresso");
    check_read_only_archive(
        &archive,
        &[
            ("documents/a long file name.txt", b"iso\n"),
            ("documents/perché.bin", &large),
        ],
    );
}

#[test]
fn ar_archives_are_listed_verified_and_extracted() {
    let scratch = Scratch::new("ar");
    let archive = scratch.0.join("library.a");
    write_fixture(
        &archive,
        lib::archive_write_set_format_ar_svr4,
        None,
        &[
            Node::File("first.o", b"one"),
            Node::File("second.o", b"two!"),
        ],
    );
    assert_eq!(names(&archive), ["first.o", "second.o"]);
    check_read_only_archive(&archive, &[("first.o", b"one"), ("second.o", b"two!")]);
}

#[test]
fn hostile_tar_entries_never_escape_the_destination() {
    let scratch = Scratch::new("hostile-tar");
    let archive = scratch.0.join("hostile.tar");
    let destination = scratch.0.join("out");
    fs::create_dir(&destination).unwrap();
    write_fixture(
        &archive,
        lib::archive_write_set_format_pax_restricted,
        None,
        &[
            Node::File("../escape-parent.txt", b"evil"),
            Node::File("/tmp/proziphl-absolute-escape.txt", b"evil"),
            Node::File("folder/../../escape-nested.txt", b"evil"),
            // A link pointing outside, then a file written "through" it.
            Node::Symlink("link", ".."),
            Node::File("link/escape-through-link.txt", b"evil"),
            Node::Symlink("absolute-link", "/"),
            // Hard links to a file outside and to a file inside.
            Node::Hardlink("hard-outside", "../victim.txt"),
            Node::File("inside.txt", b"good"),
            Node::Hardlink("hard-inside", "inside.txt"),
        ],
    );
    let victim = scratch.0.join("victim.txt");
    fs::write(&victim, b"untouched").unwrap();
    assert_eq!(verify(&archive, "").unwrap(), 5);

    let summary = extract(
        &archive,
        "",
        None,
        &options(&destination, Conflict::Replace),
    )
    .unwrap();
    // Written: inside.txt, and link/escape-through-link.txt as an ordinary
    // file under a real "link" directory, because links are never created.
    assert_eq!(summary.written, 2);
    assert_eq!(summary.skipped, 7);
    assert_eq!(fs::read(destination.join("inside.txt")).unwrap(), b"good");
    let link = destination.join("link");
    assert!(fs::symlink_metadata(&link).unwrap().is_dir());
    assert_eq!(
        fs::read(link.join("escape-through-link.txt")).unwrap(),
        b"evil"
    );
    for name in ["absolute-link", "hard-outside", "hard-inside"] {
        assert!(
            fs::symlink_metadata(destination.join(name)).is_err(),
            "{name}"
        );
    }

    // Nothing was written next to the destination or at the absolute path.
    let mut beside: Vec<String> = fs::read_dir(&scratch.0)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    beside.sort();
    assert_eq!(beside, ["hostile.tar", "out", "victim.txt"]);
    assert!(!Path::new("/tmp/proziphl-absolute-escape.txt").exists());
    assert_eq!(fs::read(&victim).unwrap(), b"untouched");
    assert!(leftover_staging_files(&destination).is_empty());
}

#[cfg(unix)]
#[test]
fn hostile_tar_cannot_write_through_an_existing_symlink() {
    // The destination already holds a link to a directory outside it (for
    // example left by an earlier tool); a TAR entry below that link must not
    // be written through it.
    let scratch = Scratch::new("tar-existing-link");
    let outside = scratch.0.join("outside");
    let destination = scratch.0.join("out");
    fs::create_dir(&outside).unwrap();
    fs::create_dir(&destination).unwrap();
    std::os::unix::fs::symlink(&outside, destination.join("shared")).unwrap();
    let archive = scratch.0.join("through.tar");
    write_fixture(
        &archive,
        lib::archive_write_set_format_pax_restricted,
        None,
        &[Node::File("shared/planted.txt", b"evil")],
    );
    assert!(
        extract(
            &archive,
            "",
            None,
            &options(&destination, Conflict::Replace)
        )
        .is_err()
    );
    assert_eq!(fs::read_dir(&outside).unwrap().count(), 0);
}
