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
/// - `proziphl --compress PATH...` starts a new archive with these files and
///   folders (the Windows "Send to" entry passes every selected item);
/// - `--screenshot PNG` saves a picture of the window and closes it (used by
///   the automated smoke tests); `--` ends the options.
#[derive(Debug, PartialEq, Eq)]
struct CommandLine {
    launch: Launch,
    screenshot: Option<PathBuf>,
}

/// The options that choose what the window does; at most one is allowed.
const ACTIONS: [&str; 3] = ["--extract-here", "--extract-to", "--compress"];

fn parse_args(args: impl IntoIterator<Item = OsString>) -> Result<CommandLine, String> {
    let mut args = args.into_iter();
    let mut screenshot = None;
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
                Launch::ExtractHere(path)
            } else {
                Launch::ExtractTo(path)
            }
        }
        Some(_) if paths.is_empty() => {
            return Err("--compress richiede almeno un file o una cartella.".to_owned());
        }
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

    #[test]
    fn command_line_chooses_what_the_window_does() {
        assert_eq!(launch(&[]), Launch::Home);
        assert_eq!(launch(&["a.zip"]), Launch::Open("a.zip".into()));
        assert_eq!(launch(&["a.zip", "b.zip"]), Launch::Open("a.zip".into()));
        assert_eq!(
            launch(&["--extract-here", "C:\\Dati\\foto è.7z"]),
            Launch::ExtractHere("C:\\Dati\\foto è.7z".into())
        );
        assert_eq!(
            launch(&["--extract-to", "D:\\Archivi\\città.zip"]),
            Launch::ExtractTo("D:\\Archivi\\città.zip".into())
        );
        assert_eq!(
            launch(&["--compress", "uno.txt", "Cartella", "due.pdf"]),
            Launch::Compress(vec!["uno.txt".into(), "Cartella".into(), "due.pdf".into()])
        );
        assert_eq!(
            launch(&["--", "--compress"]),
            Launch::Open("--compress".into())
        );
        let line = parse(&["--screenshot", "shot.png", "--extract-here", "a.zip"]).unwrap();
        assert_eq!(line.screenshot, Some(PathBuf::from("shot.png")));
        assert_eq!(line.launch, Launch::ExtractHere("a.zip".into()));
    }

    #[test]
    fn command_line_rejects_ambiguous_requests() {
        for args in [
            &["--extract-here"][..],
            &["--extract-here", "a.zip", "b.zip"],
            &["--compress"],
            &["--compress", "--extract-here", "a.zip"],
            &["--extract-to"],
            &["--extract-to", "a.zip", "b.zip"],
            &["--extract-here", "--extract-to", "a.zip"],
            &["--extract-to", "--extract-to", "a.zip"],
            &["--delete", "a.zip"],
            &["--screenshot"],
        ] {
            assert!(parse(args).is_err(), "{args:?}");
        }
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
