#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod archive;
mod archive_sys;
mod design;
mod interface;

use eframe::egui;
use interface::Launch;
use std::ffi::OsString;
use std::path::PathBuf;
use std::time::Duration;

struct ScreenCapture {
    path: PathBuf,
    frames: u16,
    result: std::sync::Arc<std::sync::Mutex<Option<Result<(), String>>>>,
}

impl ScreenCapture {
    /// Draws the frames, saves the screenshot and closes the window. If the
    /// window shows an error message (`error`) when the screenshot is taken,
    /// the image is still saved but the capture fails, so that automated
    /// smoke tests notice that, for example, an archive did not open.
    fn draw(&mut self, ctx: &egui::Context, error: Option<&str>) {
        self.frames = self.frames.saturating_add(1);
        if self.frames < 120 {
            ctx.request_repaint_after(Duration::from_millis(12));
        } else if self.frames == 120 {
            ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(egui::UserData::default()));
            ctx.request_repaint_after(Duration::from_millis(12));
        } else {
            let image = ctx.input(|input| {
                input.events.iter().find_map(|event| match event {
                    egui::Event::Screenshot { image, .. } => Some(image.clone()),
                    _ => None,
                })
            });
            if let Some(image) = image {
                let pixels: Vec<_> = image
                    .pixels
                    .iter()
                    .flat_map(|pixel| pixel.to_array())
                    .collect();
                let result = (|| {
                    if let Some(parent) = self
                        .path
                        .parent()
                        .filter(|path| !path.as_os_str().is_empty())
                    {
                        std::fs::create_dir_all(parent)?;
                    }
                    image::save_buffer_with_format(
                        &self.path,
                        &pixels,
                        image.width() as u32,
                        image.height() as u32,
                        image::ColorType::Rgba8,
                        image::ImageFormat::Png,
                    )?;
                    match error {
                        Some(message) => {
                            Err(format!("La finestra mostra un errore: {message}").into())
                        }
                        None => Ok(()),
                    }
                })()
                .map_err(|error: Box<dyn std::error::Error>| error.to_string());
                *self.result.lock().expect("screenshot result") = Some(result);
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            } else if self.frames < 360 {
                ctx.request_repaint_after(Duration::from_millis(12));
            } else {
                *self.result.lock().expect("screenshot result") =
                    Some(Err("Il disegno della finestra non è arrivato.".to_owned()));
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
        }
    }
}

/// Window and taskbar icon, rendered from `packaging/proziphl.svg`.
const WINDOW_ICON: &[u8] = include_bytes!("../packaging/proziphl-256.png");

fn window_icon() -> Result<egui::IconData, image::ImageError> {
    let icon =
        image::load_from_memory_with_format(WINDOW_ICON, image::ImageFormat::Png)?.into_rgba8();
    let (width, height) = icon.dimensions();
    Ok(egui::IconData {
        rgba: icon.into_raw(),
        width,
        height,
    })
}

/// The command line, as used by the desktop entries and the Windows
/// installer:
///
/// - `proziphl [ARCHIVE]` opens an archive (or the home page);
/// - `proziphl --extract-here ARCHIVE` extracts it into a new folder next to
///   it, never replacing existing files;
/// - `proziphl --extract-to ARCHIVE` opens it and shows the extraction
///   window, where the user chooses the destination folder;
/// - `--destination DIR`, only with `--extract-here` or `--extract-to`,
///   extracts into (or suggests) `DIR` instead of the archive's folder (used
///   by the Thunar archive plug-in, whose drag-and-drop "Extract here" names
///   the folder the archive was dropped on);
/// - `proziphl --compress PATH...` starts a new archive with these files and
///   folders (the Windows "Send to" entry passes every selected item);
/// - `proziphl --compress-zip PATH...` creates a ZIP archive with them at
///   once, next to the first item, under a name that is not taken yet, and
///   shows it ("Compress to ZIP" in the file managers and in "Send to");
/// - `--screenshot PNG` saves a picture of the window and closes it (used by
///   the automated smoke tests); `--` ends the options.
#[derive(Debug, PartialEq, Eq)]
struct CommandLine {
    launch: Launch,
    screenshot: Option<PathBuf>,
}

/// The options that choose what the window does; at most one is allowed.
const ACTIONS: [&str; 4] = [
    "--extract-here",
    "--extract-to",
    "--compress",
    "--compress-zip",
];

fn parse_args(args: impl IntoIterator<Item = OsString>) -> Result<CommandLine, String> {
    let mut args = args.into_iter();
    let mut screenshot = None;
    let mut destination = None;
    let mut action = None;
    let mut paths = Vec::new();
    let mut options_ended = false;
    while let Some(arg) = args.next() {
        let option = if options_ended {
            None
        } else {
            arg.to_str().filter(|text| text.starts_with("--"))
        };
        match option {
            None => paths.push(PathBuf::from(arg)),
            Some("--") => options_ended = true,
            Some("--screenshot") => {
                let path = args.next().ok_or("Specificare il percorso del PNG.")?;
                screenshot = Some(PathBuf::from(path));
            }
            Some("--destination") => {
                let path = args
                    .next()
                    .ok_or("Specificare la cartella di destinazione.")?;
                if destination.replace(PathBuf::from(path)).is_some() {
                    return Err("Indicare una sola cartella di destinazione.".to_owned());
                }
            }
            Some(other) => {
                let Some(&name) = ACTIONS.iter().find(|name| **name == other) else {
                    return Err(format!("Opzione sconosciuta: {other}"));
                };
                if let Some(previous) = action.replace(name) {
                    return Err(format!("Usare {previous} oppure {name}, non entrambi."));
                }
            }
        }
    }
    let launch = match action {
        Some(name @ ("--extract-here" | "--extract-to")) => {
            let Ok([path]) = <[PathBuf; 1]>::try_from(paths) else {
                return Err(format!("{name} richiede un solo archivio."));
            };
            if name == "--extract-here" {
                Launch::ExtractHere {
                    archive: path,
                    destination,
                }
            } else {
                Launch::ExtractTo {
                    archive: path,
                    destination,
                }
            }
        }
        _ if destination.is_some() => {
            return Err("--destination si usa solo con --extract-here o --extract-to.".to_owned());
        }
        Some(name) if paths.is_empty() => {
            return Err(format!("{name} richiede almeno un file o una cartella."));
        }
        Some("--compress-zip") => Launch::CompressZip(paths),
        Some(_) => Launch::Compress(paths),
        // Extra paths are ignored, as before: only one archive is opened.
        None => paths.into_iter().next().map_or(Launch::Home, Launch::Open),
    };
    Ok(CommandLine { launch, screenshot })
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    archive::init();
    let CommandLine {
        launch: initial,
        screenshot,
    } = parse_args(std::env::args_os().skip(1))?;
    let capturing = screenshot.is_some();
    let capture_result = std::sync::Arc::new(std::sync::Mutex::new(None));
    let capture = screenshot.map(|path| ScreenCapture {
        path,
        frames: 0,
        result: capture_result.clone(),
    });

    let mut viewport = egui::ViewportBuilder::default()
        .with_title("ProZipHL")
        .with_app_id("proziphl")
        .with_inner_size([1120.0, 735.0])
        .with_min_inner_size([770.0, 560.0])
        .with_drag_and_drop(true)
        .with_icon(window_icon()?);
    if capturing {
        viewport = viewport.with_active(false);
        #[cfg(windows)]
        {
            viewport = viewport.with_window_level(egui::WindowLevel::AlwaysOnBottom);
        }
    }
    let options = eframe::NativeOptions {
        viewport,
        persist_window: false,
        hardware_acceleration: eframe::HardwareAcceleration::Preferred,
        #[cfg(target_os = "macos")]
        event_loop_builder: if capturing {
            Some(Box::new(|builder| {
                use winit::platform::macos::EventLoopBuilderExtMacOS;
                builder.with_activate_ignoring_other_apps(false);
            }))
        } else {
            None
        },
        ..Default::default()
    };
    eframe::run_native(
        "ProZipHL",
        options,
        Box::new(move |cc| {
            // winit's X11 back-end has just reset LC_CTYPE from the
            // environment; restore the UTF-8 locale libarchive needs.
            archive::init();
            design::install(&cc.egui_ctx);
            Ok(Box::new(interface::ProZip::new(capture, initial)))
        }),
    )?;
    if capturing {
        capture_result
            .lock()
            .expect("screenshot result")
            .take()
            .ok_or("La finestra è stata chiusa prima della cattura.")??;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{CommandLine, Launch, parse_args};
    use std::path::PathBuf;

    fn parse(args: &[&str]) -> Result<CommandLine, String> {
        parse_args(args.iter().map(Into::into))
    }

    fn launch(args: &[&str]) -> Launch {
        parse(args).expect("valid command line").launch
    }

    fn extract_here(archive: impl Into<PathBuf>) -> Launch {
        Launch::ExtractHere {
            archive: archive.into(),
            destination: None,
        }
    }

    fn extract_to(archive: impl Into<PathBuf>) -> Launch {
        Launch::ExtractTo {
            archive: archive.into(),
            destination: None,
        }
    }

    #[test]
    fn command_line_chooses_what_the_window_does() {
        assert_eq!(launch(&[]), Launch::Home);
        assert_eq!(launch(&["a.zip"]), Launch::Open("a.zip".into()));
        assert_eq!(launch(&["a.zip", "b.zip"]), Launch::Open("a.zip".into()));
        assert_eq!(
            launch(&["--extract-here", "C:\\Dati\\foto è.7z"]),
            extract_here("C:\\Dati\\foto è.7z")
        );
        assert_eq!(
            launch(&["--extract-to", "D:\\Archivi\\città.zip"]),
            extract_to("D:\\Archivi\\città.zip")
        );
        assert_eq!(
            launch(&["--compress", "uno.txt", "Cartella", "due.pdf"]),
            Launch::Compress(vec!["uno.txt".into(), "Cartella".into(), "due.pdf".into()])
        );
        assert_eq!(
            launch(&["--compress-zip", "Foto 2026", "--", "--note.txt"]),
            Launch::CompressZip(vec!["Foto 2026".into(), "--note.txt".into()])
        );
        assert_eq!(
            launch(&["--", "--compress"]),
            Launch::Open("--compress".into())
        );
        let line = parse(&["--screenshot", "shot.png", "--extract-here", "a.zip"]).unwrap();
        assert_eq!(line.screenshot, Some(PathBuf::from("shot.png")));
        assert_eq!(line.launch, extract_here("a.zip"));
        assert_eq!(
            launch(&[
                "--destination",
                "/home/anna/Foto",
                "--extract-here",
                "a.zip"
            ]),
            Launch::ExtractHere {
                archive: "a.zip".into(),
                destination: Some("/home/anna/Foto".into()),
            }
        );
        assert_eq!(
            launch(&["--extract-to", "a.zip", "--destination", "--compress"]),
            Launch::ExtractTo {
                archive: "a.zip".into(),
                destination: Some("--compress".into()),
            }
        );
    }

    #[test]
    fn command_line_rejects_ambiguous_requests() {
        for args in [
            &["--extract-here"][..],
            &["--extract-here", "a.zip", "b.zip"],
            &["--compress"],
            &["--compress", "--extract-here", "a.zip"],
            &["--compress-zip"],
            &["--compress-zip", "a.txt", "--compress", "b.txt"],
            &["--compress-zip", "a.txt", "--destination", "/tmp"],
            &["--extract-to"],
            &["--extract-to", "a.zip", "b.zip"],
            &["--extract-here", "--extract-to", "a.zip"],
            &["--extract-to", "--extract-to", "a.zip"],
            &["--delete", "a.zip"],
            &["--screenshot"],
            &["--extract-here", "a.zip", "--destination"],
            &["--destination", "d", "a.zip"],
            &["--destination", "d", "--compress", "a.txt"],
            &[
                "--destination",
                "d",
                "--destination",
                "e",
                "--extract-to",
                "a.zip",
            ],
        ] {
            assert!(parse(args).is_err(), "{args:?}");
        }
    }

    /// The keys of a key-file group (`[Desktop Entry]`, `[Desktop Action
    /// NAME]` or `[Nemo Action]`), from one of the files in `packaging/`.
    fn desktop_group(file: &str, group: &str) -> Vec<(&'static str, &'static str)> {
        let text = match file {
            "proziphl.desktop" => include_str!("../packaging/proziphl.desktop"),
            "kde/proziphl-extract.desktop" => {
                include_str!("../packaging/kde/proziphl-extract.desktop")
            }
            "kde/proziphl-compress.desktop" => {
                include_str!("../packaging/kde/proziphl-compress.desktop")
            }
            "nemo/proziphl-extract-here.nemo_action" => {
                include_str!("../packaging/nemo/proziphl-extract-here.nemo_action")
            }
            "nemo/proziphl-extract-to.nemo_action" => {
                include_str!("../packaging/nemo/proziphl-extract-to.nemo_action")
            }
            "nemo/proziphl-compress.nemo_action" => {
                include_str!("../packaging/nemo/proziphl-compress.nemo_action")
            }
            "nemo/proziphl-compress-zip.nemo_action" => {
                include_str!("../packaging/nemo/proziphl-compress-zip.nemo_action")
            }
            _ => panic!("unknown file {file}"),
        };
        let header = format!("[{group}]");
        let keys: Vec<_> = text
            .lines()
            .skip_while(|line| *line != header)
            .skip(1)
            .take_while(|line| !line.starts_with('['))
            .filter(|line| !line.is_empty() && !line.starts_with('#'))
            .map(|line| line.split_once('=').expect("key=value line"))
            .collect();
        assert!(!keys.is_empty(), "{file}: no group {header}");
        keys
    }

    fn key(group: &[(&'static str, &'static str)], name: &str) -> &'static str {
        group
            .iter()
            .find(|(key, _)| *key == name)
            .unwrap_or_else(|| panic!("missing key {name}"))
            .1
    }

    /// Runs a desktop-entry `Exec` line through `parse_args` the way a file
    /// manager would, with `%f` / `%F` replaced by the given selection.
    fn exec_launch(exec: &str, selection: &[&str]) -> Launch {
        let mut words = exec.split(' ');
        assert_eq!(words.next(), Some("proziphl"), "{exec}");
        let mut args = Vec::new();
        for word in words {
            match word {
                "%f" => args.push(selection[0]),
                "%F" => args.extend_from_slice(selection),
                _ => {
                    assert!(!word.contains('%'), "unexpected field code in {exec}");
                    args.push(word);
                }
            }
        }
        launch(&args)
    }

    #[test]
    fn kde_service_menus_run_the_matching_actions() {
        let archive = "/home/anna/Scaricati/città è.zip";
        let extract = desktop_group("kde/proziphl-extract.desktop", "Desktop Entry");
        assert_eq!(key(&extract, "Type"), "Service");
        assert_eq!(key(&extract, "X-KDE-Protocols"), "file");
        assert_eq!(key(&extract, "X-KDE-RequiredNumberOfUrls"), "1");
        // The same archive types as "Open with" in the application entry.
        assert_eq!(
            key(&extract, "MimeType"),
            key(
                &desktop_group("proziphl.desktop", "Desktop Entry"),
                "MimeType"
            )
        );
        assert_eq!(key(&extract, "Actions"), "extractHere;extractTo;");
        let here = desktop_group("kde/proziphl-extract.desktop", "Desktop Action extractHere");
        assert_eq!(
            exec_launch(key(&here, "Exec"), &[archive]),
            extract_here(archive)
        );
        let to = desktop_group("kde/proziphl-extract.desktop", "Desktop Action extractTo");
        assert_eq!(
            exec_launch(key(&to, "Exec"), &[archive]),
            extract_to(archive)
        );

        let compress = desktop_group("kde/proziphl-compress.desktop", "Desktop Entry");
        assert_eq!(key(&compress, "Type"), "Service");
        assert_eq!(key(&compress, "X-KDE-Protocols"), "file");
        assert_eq!(key(&compress, "MimeType"), "all/all;");
        assert_eq!(key(&compress, "Actions"), "compress;compressZip;");
        let action = desktop_group("kde/proziphl-compress.desktop", "Desktop Action compress");
        let selection = ["/home/anna/Documenti/uno.txt", "/home/anna/Foto 2026"];
        assert_eq!(
            exec_launch(key(&action, "Exec"), &selection),
            Launch::Compress(selection.iter().map(PathBuf::from).collect())
        );
        let action = desktop_group(
            "kde/proziphl-compress.desktop",
            "Desktop Action compressZip",
        );
        assert_eq!(
            exec_launch(key(&action, "Exec"), &selection),
            Launch::CompressZip(selection.iter().map(PathBuf::from).collect())
        );

        // Every action shows the program's name and icon, in English and
        // Italian.
        for (file, group) in [
            ("kde/proziphl-extract.desktop", "Desktop Action extractHere"),
            ("kde/proziphl-extract.desktop", "Desktop Action extractTo"),
            ("kde/proziphl-compress.desktop", "Desktop Action compress"),
            (
                "kde/proziphl-compress.desktop",
                "Desktop Action compressZip",
            ),
        ] {
            let action = desktop_group(file, group);
            assert!(key(&action, "Name").contains("ProZipHL"), "{group}");
            assert!(key(&action, "Name[it]").contains("ProZipHL"), "{group}");
            assert_eq!(key(&action, "Icon"), "proziphl");
        }
    }

    /// Expands a Nemo action's `Exec` line with `Quote=double` the way Nemo
    /// does (each path of `%F` inside double quotes, separated by spaces;
    /// Nemo 5.6+ also escapes `\\`, `"`, `$` and `` ` `` in the path, older
    /// versions do not), then splits it into words like
    /// `g_spawn_command_line_async` (`g_shell_parse_argv`) and runs the words
    /// through `parse_args`.
    fn nemo_launch(exec: &str, selection: &[&str], escape: bool) -> Launch {
        let quoted: Vec<String> = selection
            .iter()
            .map(|path| {
                let mut word = String::from('"');
                for c in path.chars() {
                    if escape && matches!(c, '\\' | '"' | '$' | '`') {
                        word.push('\\');
                    }
                    word.push(c);
                }
                word.push('"');
                word
            })
            .collect();
        assert_eq!(exec.matches('%').count(), 1, "{exec}");
        let line = exec.replace("%F", &quoted.join(" "));

        // A shell-word splitter for what Nemo produces: unquoted words and
        // double-quoted strings in which a backslash escapes the next
        // character.
        let mut words = Vec::new();
        let mut chars = line.chars();
        let mut word: Option<String> = None;
        while let Some(c) = chars.next() {
            match c {
                ' ' => words.extend(word.take()),
                '"' => {
                    let word = word.get_or_insert_with(String::new);
                    loop {
                        match chars.next().expect("closing quote") {
                            '"' => break,
                            '\\' => word.push(chars.next().expect("escaped character")),
                            c => word.push(c),
                        }
                    }
                }
                c => {
                    assert!(!matches!(c, '\'' | '\\' | '$' | '`'), "{line}");
                    word.get_or_insert_with(String::new).push(c);
                }
            }
        }
        words.extend(word);
        assert_eq!(
            words.first().map(String::as_str),
            Some("proziphl"),
            "{line}"
        );
        let args: Vec<&str> = words[1..].iter().map(String::as_str).collect();
        launch(&args)
    }

    #[test]
    fn nemo_actions_run_the_matching_actions() {
        let mime = key(
            &desktop_group("proziphl.desktop", "Desktop Entry"),
            "MimeType",
        );
        let archive = "/home/anna/Scaricati/città è.zip";
        let odd = "/home/anna/l'archivio \"$HOME\" `x`\\.7z";
        for (file, expected) in [
            (
                "nemo/proziphl-extract-here.nemo_action",
                extract_here as fn(PathBuf) -> Launch,
            ),
            ("nemo/proziphl-extract-to.nemo_action", extract_to),
        ] {
            let action = desktop_group(file, "Nemo Action");
            assert_eq!(key(&action, "Selection"), "s", "{file}");
            // The same archive types as "Open with" in the application entry.
            assert_eq!(key(&action, "Mimetypes"), mime, "{file}");
            let exec = key(&action, "Exec");
            for escape in [true, false] {
                assert_eq!(
                    nemo_launch(exec, &[archive], escape),
                    expected(archive.into()),
                    "{file}"
                );
            }
            assert_eq!(nemo_launch(exec, &[odd], true), expected(odd.into()));
        }

        let selection = ["/home/anna/Documenti/uno.txt", "/home/anna/Foto 2026", odd];
        for (file, expected) in [
            (
                "nemo/proziphl-compress.nemo_action",
                Launch::Compress as fn(Vec<PathBuf>) -> Launch,
            ),
            (
                "nemo/proziphl-compress-zip.nemo_action",
                Launch::CompressZip,
            ),
        ] {
            let action = desktop_group(file, "Nemo Action");
            assert_eq!(key(&action, "Selection"), "notnone", "{file}");
            assert_eq!(key(&action, "Extensions"), "any;", "{file}");
            assert_eq!(
                nemo_launch(key(&action, "Exec"), &selection, true),
                expected(selection.iter().map(PathBuf::from).collect()),
                "{file}"
            );
        }

        for file in [
            "nemo/proziphl-extract-here.nemo_action",
            "nemo/proziphl-extract-to.nemo_action",
            "nemo/proziphl-compress.nemo_action",
            "nemo/proziphl-compress-zip.nemo_action",
        ] {
            let action = desktop_group(file, "Nemo Action");
            assert!(key(&action, "Name").contains("ProZipHL"), "{file}");
            assert!(key(&action, "Name[it]").contains("ProZipHL"), "{file}");
            assert!(!key(&action, "Name").contains('%'), "{file}");
            assert!(!key(&action, "Comment").contains('%'), "{file}");
            assert_eq!(key(&action, "Icon-Name"), "proziphl", "{file}");
            assert_eq!(key(&action, "Quote"), "double", "{file}");
            assert_eq!(key(&action, "UriScheme"), "file", "{file}");
            assert_eq!(key(&action, "Dependencies"), "proziphl;", "{file}");
        }
    }

    /// Runs `packaging/thunar/proziphl.tap` the way the Thunar archive
    /// plug-in does (`g_spawn_async` with an argument vector, no shell
    /// parsing of the paths), with a stand-in `proziphl` first on `PATH`
    /// that records its arguments, and returns what each `proziphl` run
    /// would do.
    #[cfg(unix)]
    fn thunar_launches(action: &str, folder: &str, files: &[&str]) -> Vec<Launch> {
        use std::os::unix::ffi::OsStrExt;
        use std::os::unix::fs::PermissionsExt;

        let dir =
            std::env::temp_dir().join(format!("proziphl-thunar-{action}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let bin = dir.join("bin");
        std::fs::create_dir_all(&bin).unwrap();
        let stub = bin.join("proziphl");
        std::fs::write(
            &stub,
            "#!/bin/sh\nprintf '%s\\0' \"$@\" > \"$PROZIPHL_LOG.$$\"\n",
        )
        .unwrap();
        std::fs::set_permissions(&stub, std::fs::Permissions::from_mode(0o755)).unwrap();
        let mut path = std::ffi::OsString::from(&bin);
        if let Some(rest) = std::env::var_os("PATH") {
            path.push(":");
            path.push(rest);
        }
        let status = std::process::Command::new("sh")
            .arg(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/packaging/thunar/proziphl.tap"
            ))
            .arg(action)
            .arg(folder)
            .args(files)
            .env("PATH", path)
            .env("PROZIPHL_LOG", dir.join("run"))
            .status()
            .expect("sh runs");
        assert!(status.success(), "{action}: {status}");

        let mut launches = Vec::new();
        for entry in std::fs::read_dir(&dir).unwrap() {
            let entry = entry.unwrap();
            if !entry.file_name().as_bytes().starts_with(b"run.") {
                continue;
            }
            let bytes = std::fs::read(entry.path()).unwrap();
            let args = bytes
                .strip_suffix(b"\0")
                .unwrap_or(&bytes)
                .split(|byte| *byte == 0)
                .map(|arg| std::ffi::OsStr::from_bytes(arg).to_owned());
            launches.push(parse_args(args).expect("valid command line").launch);
        }
        std::fs::remove_dir_all(&dir).unwrap();
        launches
    }

    #[cfg(unix)]
    #[test]
    fn thunar_archive_plugin_wrapper_runs_the_matching_actions() {
        let folder = "/home/anna/Scaricati";
        let archive = "/home/anna/Scaricati/città è.zip";
        let odd = "/home/anna/l'archivio \"$HOME\" `x`\\ --compress.7z";
        let dropped_on = "/home/anna/Foto 2026";

        // "Extract Here" from the context menu (the archive's folder) and
        // from a drag and drop (the folder it was dropped on).
        for destination in [folder, dropped_on] {
            assert_eq!(
                thunar_launches("extract-here", destination, &[archive]),
                [Launch::ExtractHere {
                    archive: archive.into(),
                    destination: Some(destination.into()),
                }]
            );
        }
        assert_eq!(
            thunar_launches("extract-to", folder, &[odd]),
            [Launch::ExtractTo {
                archive: odd.into(),
                destination: Some(folder.into()),
            }]
        );
        // Several archives: one window each.
        let launches = thunar_launches("extract-here", folder, &[archive, odd]);
        assert_eq!(launches.len(), 2);
        for path in [archive, odd] {
            assert!(launches.contains(&Launch::ExtractHere {
                archive: path.into(),
                destination: Some(folder.into()),
            }));
        }

        let selection = ["/home/anna/Documenti/uno.txt", "/home/anna/Foto 2026", odd];
        assert_eq!(
            thunar_launches("create", folder, &selection),
            [Launch::Compress(
                selection.iter().map(PathBuf::from).collect()
            )]
        );
    }

    #[test]
    fn window_icon_is_a_square_rgba_image() {
        let icon = super::window_icon().expect("embedded icon decodes");
        assert_eq!((icon.width, icon.height), (256, 256));
        assert_eq!(icon.rgba.len(), 256 * 256 * 4);
        let (pixels, rest) = icon.rgba.as_chunks::<4>();
        assert!(rest.is_empty());
        assert!(pixels.iter().any(|pixel| pixel[3] == 255));
    }
}
