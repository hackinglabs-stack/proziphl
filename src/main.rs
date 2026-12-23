#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod archive;
mod archive_sys;
mod design;
mod interface;

use eframe::egui;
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

fn main() -> Result<(), Box<dyn std::error::Error>> {
    archive::init();
    let mut args = std::env::args_os().skip(1);
    let mut screenshot = None;
    let mut initial = None;
    while let Some(arg) = args.next() {
        if arg == "--screenshot" {
            screenshot = Some(PathBuf::from(
                args.next().ok_or("Specificare il percorso del PNG.")?,
            ));
        } else if initial.is_none() {
            initial = Some(PathBuf::from(arg));
        }
    }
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
