use crate::ScreenCapture;
use crate::archive::{self, Conflict, ExtractOptions, Format, Kind, Limits, Listing};
use crate::design::{
    self, ACCENT, BG, BORDER, ButtonStyle, GREEN, INK, Icon, MUTED, RAIL, RAIL_MUTED, TINT, WHITE,
};
use eframe::egui::{
    self, Align2, Color32, Context, Rect, RichText, Sense, Stroke, Ui, Vec2, pos2, vec2,
};
use std::collections::{BTreeMap, BTreeSet};
use std::io;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver};
use std::time::Duration;

const EXTENSIONS: &[&str] = &[
    "zip", "7z", "rar", "tar", "gz", "tgz", "bz2", "tbz", "tbz2", "xz", "txz", "lzma", "zst",
    "lz4", "iso", "lzh", "lha", "arj", "cab", "cpio", "deb", "rpm", "xar", "jar", "xpi", "war",
    "apk", "epub", "cbz", "cbr",
];

/// What the window does when it starts, chosen on the command line (and by
/// the Windows Explorer and "Send to" entries the installer can add).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Launch {
    /// The home page.
    Home,
    /// Open an archive.
    Open(PathBuf),
    /// Extract an archive into a new folder next to it (or inside
    /// `destination`), never replacing existing files, then show its
    /// contents.
    ExtractHere {
        archive: PathBuf,
        destination: Option<PathBuf>,
    },
    /// Open an archive and show the extraction window at once, so that the
    /// user chooses the destination folder (suggested: `destination`, or the
    /// archive's folder) and the options.
    ExtractTo {
        archive: PathBuf,
        destination: Option<PathBuf>,
    },
    /// Start a new archive with these files and folders.
    Compress(Vec<PathBuf>),
    /// Create a ZIP archive with these files and folders at once, next to
    /// the first one (see `archive::zip_next_to`), then show it.
    CompressZip(Vec<PathBuf>),
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Page {
    Home,
    Create,
    Archive,
}

struct Opened {
    path: PathBuf,
    listing: Listing,
    password: String,
    folder: String,
    query: String,
    selected: BTreeSet<usize>,
}

struct Draft {
    sources: Vec<PathBuf>,
    format: Format,
    level: u8,
    password: String,
    protect: bool,
}

impl Default for Draft {
    fn default() -> Self {
        Self {
            sources: Vec::new(),
            format: Format::Zip,
            level: archive::DEFAULT_LEVEL,
            password: String::new(),
            protect: false,
        }
    }
}

#[derive(Clone)]
enum Job {
    Open {
        path: PathBuf,
        password: String,
        /// Show the extraction window once the archive is open, suggesting
        /// this destination folder.
        then_extract: Option<PathBuf>,
    },
    Create {
        paths: Vec<PathBuf>,
        destination: PathBuf,
        format: Format,
        level: u8,
        password: String,
    },
    /// "Compress to ZIP": the archive's name is chosen when the job runs.
    CompressZip {
        paths: Vec<PathBuf>,
        password: String,
    },
    Verify {
        path: PathBuf,
        password: String,
    },
    Extract {
        path: PathBuf,
        password: String,
        selection: Option<BTreeSet<usize>>,
        options: ExtractOptions,
    },
    ExtractHere {
        path: PathBuf,
        password: String,
        destination: Option<PathBuf>,
    },
    Preview {
        path: PathBuf,
        password: String,
        index: usize,
        title: String,
    },
    Edit {
        path: PathBuf,
        format: Format,
        encrypted: bool,
        password: String,
        add: Vec<PathBuf>,
        remove: BTreeSet<usize>,
    },
}

enum Outcome {
    Opened {
        path: PathBuf,
        password: String,
        listing: Listing,
        message: Option<String>,
    },
    Message(String),
    Preview {
        title: String,
        text: String,
    },
}

impl Job {
    fn run(&self) -> io::Result<Outcome> {
        match self {
            Self::Open { path, password, .. } => Self::open(path, password, None),
            Self::Create {
                paths,
                destination,
                format,
                level,
                password,
            } => {
                archive::create(paths, destination, *format, *level, password)?;
                Self::open(destination, password, Some("Archivio creato.".to_owned()))
            }
            Self::CompressZip { paths, password } => {
                let destination = archive::zip_next_to(paths)?;
                archive::create(
                    paths,
                    &destination,
                    Format::Zip,
                    archive::DEFAULT_LEVEL,
                    password,
                )?;
                let name = destination.file_name().unwrap_or_default();
                let message = format!("Archivio «{}» creato.", name.to_string_lossy());
                Self::open(&destination, password, Some(message))
            }
            Self::Verify { path, password } => {
                let count = archive::verify(path, password)?;
                Ok(Outcome::Message(format!(
                    "Verifica completata · {count} file leggibili."
                )))
            }
            Self::Extract {
                path,
                password,
                selection,
                options,
            } => {
                let summary = archive::extract(path, password, selection.as_ref(), options)?;
                Ok(Outcome::Message(extraction_message(&summary, false)))
            }
            Self::ExtractHere {
                path,
                password,
                destination,
            } => {
                let listing = archive::list(path, password)?;
                if listing.encrypted && password.is_empty() {
                    return Err(io::Error::new(
                        io::ErrorKind::PermissionDenied,
                        "Inserisci la password dell'archivio.",
                    ));
                }
                let options = match destination {
                    Some(destination) => ExtractOptions::inside(destination.clone()),
                    None => ExtractOptions::next_to(path),
                };
                let summary = archive::extract(path, password, None, &options)?;
                Ok(Outcome::Opened {
                    path: path.clone(),
                    password: password.clone(),
                    listing,
                    message: Some(extraction_message(&summary, true)),
                })
            }
            Self::Preview {
                path,
                password,
                index,
                title,
            } => {
                let text = archive::preview(path, password, *index)?;
                Ok(Outcome::Preview {
                    title: title.clone(),
                    text,
                })
            }
            Self::Edit {
                path,
                format,
                encrypted,
                password,
                add,
                remove,
            } => {
                archive::edit(path, *format, *encrypted, password, add, remove)?;
                Self::open(path, password, Some("Archivio aggiornato.".to_owned()))
            }
        }
    }

    fn open(path: &Path, password: &str, message: Option<String>) -> io::Result<Outcome> {
        let listing = archive::list(path, password)?;
        Ok(Outcome::Opened {
            path: path.to_owned(),
            password: password.to_owned(),
            listing,
            message,
        })
    }

    fn progress_text(&self) -> &'static str {
        match self {
            Self::Open { .. } => "Apertura dell’archivio",
            Self::Create { .. } | Self::CompressZip { .. } => "Creazione dell’archivio",
            Self::Verify { .. } => "Verifica dell’archivio",
            Self::Extract { .. } | Self::ExtractHere { .. } => "Estrazione dei file",
            Self::Preview { .. } => "Preparazione dell’anteprima",
            Self::Edit { .. } => "Aggiornamento dell’archivio",
        }
    }

    fn password(&mut self) -> &mut String {
        match self {
            Self::Open { password, .. }
            | Self::Create { password, .. }
            | Self::CompressZip { password, .. }
            | Self::Verify { password, .. }
            | Self::Extract { password, .. }
            | Self::ExtractHere { password, .. }
            | Self::Preview { password, .. }
            | Self::Edit { password, .. } => password,
        }
    }
}

fn extraction_message(summary: &archive::Extraction, show_folder: bool) -> String {
    let mut message = format!("Estrazione completata · {} file estratti", summary.written);
    if summary.skipped > 0 {
        message.push_str(&format!(", {} saltati", summary.skipped));
    }
    if show_folder {
        let folder = summary
            .folder
            .file_name()
            .unwrap_or(summary.folder.as_os_str());
        message.push_str(&format!(" nella cartella «{}»", folder.to_string_lossy()));
    }
    message.push('.');
    message
}

struct Pending {
    label: &'static str,
    output: Receiver<(Job, io::Result<Outcome>)>,
}

enum Dialog {
    Extraction(ExtractOptions),
    Password {
        job: Job,
        input: String,
        retry: bool,
        focus: bool,
    },
    Delete,
    Preview {
        title: String,
        text: String,
    },
}

enum Action {
    Open(PathBuf),
    PickArchive,
    Create,
    Home,
    Extract,
    Verify,
    Preview,
    Delete,
    AddFiles,
    AddFolder,
}

pub struct ProZip {
    page: Page,
    opened: Option<Opened>,
    recent: Vec<PathBuf>,
    draft: Draft,
    pending: Option<Pending>,
    notice: Option<(String, bool)>,
    dialog: Option<Dialog>,
    capture: Option<ScreenCapture>,
    initial: Option<Launch>,
    /// Safety limits chosen in the extraction window; kept for the rest of
    /// the session only (nothing is written to disk).
    limits: Limits,
}

impl ProZip {
    pub fn new(capture: Option<ScreenCapture>, initial: Launch) -> Self {
        Self {
            page: Page::Home,
            opened: None,
            recent: Vec::new(),
            draft: Draft::default(),
            pending: None,
            notice: None,
            dialog: None,
            capture,
            initial: Some(initial),
            limits: Limits::default(),
        }
    }

    /// The extraction window, with the safety limits chosen earlier in this
    /// session.
    fn extraction_dialog(&self, mut options: ExtractOptions) -> Dialog {
        options.limits = self.limits;
        Dialog::Extraction(options)
    }

    fn start(&mut self, ctx: &Context, job: Job, needs_password: bool) {
        if self.pending.is_some() {
            return;
        }
        if needs_password {
            self.dialog = Some(Dialog::Password {
                job,
                input: String::new(),
                retry: false,
                focus: true,
            });
            return;
        }
        self.notice = None;
        let (sender, output) = mpsc::channel();
        let label = job.progress_text();
        let wake = ctx.clone();
        std::thread::spawn(move || {
            let result = job.run();
            let _ = sender.send((job, result));
            wake.request_repaint();
        });
        self.pending = Some(Pending { label, output });
    }

    fn poll(&mut self, ctx: &Context) {
        let Some(pending) = &self.pending else { return };
        match pending.output.try_recv() {
            Ok((job, result)) => {
                self.pending = None;
                match result {
                    Ok(Outcome::Opened {
                        path,
                        password,
                        listing,
                        message,
                    }) => {
                        self.recent.retain(|entry| entry != &path);
                        self.recent.insert(0, path.clone());
                        self.recent.truncate(8);
                        self.page = Page::Archive;
                        self.opened = Some(Opened {
                            path,
                            listing,
                            password,
                            folder: String::new(),
                            query: String::new(),
                            selected: BTreeSet::new(),
                        });
                        if matches!(job, Job::Create { .. }) {
                            self.draft = Draft::default();
                        }
                        if let Job::Open {
                            then_extract: Some(destination),
                            ..
                        } = &job
                        {
                            self.dialog = Some(
                                self.extraction_dialog(ExtractOptions::inside(destination.clone())),
                            );
                        }
                        if let Some(message) = message {
                            self.notice = Some((message, false));
                        }
                    }
                    Ok(Outcome::Message(message)) => self.notice = Some((message, false)),
                    Ok(Outcome::Preview { title, text }) => {
                        self.dialog = Some(Dialog::Preview { title, text })
                    }
                    Err(error)
                        if error.kind() == io::ErrorKind::PermissionDenied
                            && error.to_string().to_lowercase().contains("password") =>
                    {
                        let mut job = job;
                        if !matches!(job, Job::Create { .. } | Job::CompressZip { .. }) {
                            let retry = !job.password().is_empty();
                            self.dialog = Some(Dialog::Password {
                                job,
                                input: String::new(),
                                retry,
                                focus: true,
                            });
                        } else {
                            self.notice = Some((error.to_string(), true));
                        }
                    }
                    Err(error) => {
                        let mut message = error.to_string();
                        if matches!(job, Job::Extract { .. } | Job::ExtractHere { .. })
                            && matches!(
                                error.kind(),
                                io::ErrorKind::QuotaExceeded | io::ErrorKind::StorageFull
                            )
                        {
                            message.push_str(LIMITS_HINT);
                        }
                        self.notice = Some((message, true));
                    }
                }
            }
            Err(mpsc::TryRecvError::Disconnected) => {
                self.pending = None;
                self.notice = Some(("L'operazione si è interrotta.".to_owned(), true));
            }
            Err(mpsc::TryRecvError::Empty) => ctx.request_repaint_after(Duration::from_millis(100)),
        }
    }

    fn add_to_draft(&mut self, paths: Vec<PathBuf>) {
        for path in paths {
            if !self.draft.sources.contains(&path) {
                self.draft.sources.push(path);
            }
        }
    }

    fn action(&mut self, ctx: &Context, action: Action) {
        if self.pending.is_some() || self.dialog.is_some() {
            return;
        }
        match action {
            Action::Home => {
                self.page = Page::Home;
                self.notice = None;
            }
            Action::Create => {
                self.page = Page::Create;
                self.notice = None;
            }
            Action::PickArchive => {
                if let Some(path) = rfd::FileDialog::new()
                    .set_title("Apri un archivio")
                    .add_filter("Archivi", EXTENSIONS)
                    .add_filter("Tutti i file", &["*"])
                    .pick_file()
                {
                    self.action(ctx, Action::Open(path));
                }
            }
            Action::Open(path) => self.start(
                ctx,
                Job::Open {
                    path,
                    password: String::new(),
                    then_extract: None,
                },
                false,
            ),
            Action::AddFiles | Action::AddFolder => {
                let folder = matches!(action, Action::AddFolder);
                let picker = rfd::FileDialog::new().set_title(if folder {
                    "Aggiungi una cartella"
                } else {
                    "Aggiungi file"
                });
                let inputs = if folder {
                    picker.pick_folder().into_iter().collect()
                } else {
                    picker.pick_files().unwrap_or_default()
                };
                if !inputs.is_empty() {
                    if self.page == Page::Create {
                        self.add_to_draft(inputs);
                    } else {
                        self.edit(ctx, inputs, BTreeSet::new());
                    }
                }
            }
            Action::Extract => {
                if let Some(opened) = &self.opened {
                    self.dialog =
                        Some(self.extraction_dialog(ExtractOptions::next_to(&opened.path)));
                }
            }
            Action::Verify => {
                if let Some(opened) = &self.opened {
                    self.start(
                        ctx,
                        Job::Verify {
                            path: opened.path.clone(),
                            password: opened.password.clone(),
                        },
                        opened.listing.encrypted && opened.password.is_empty(),
                    );
                }
            }
            Action::Preview => {
                if let Some(opened) = &self.opened
                    && let Some(item) = opened.selected_file()
                {
                    self.start(
                        ctx,
                        Job::Preview {
                            path: opened.path.clone(),
                            password: opened.password.clone(),
                            index: item.index,
                            title: item.name.clone(),
                        },
                        item.encrypted && opened.password.is_empty(),
                    );
                }
            }
            Action::Delete => {
                if self.opened.as_ref().is_some_and(|opened| {
                    !opened.selected.is_empty() && opened.listing.writable.is_some()
                }) {
                    self.dialog = Some(Dialog::Delete);
                }
            }
        }
    }

    fn edit(&mut self, ctx: &Context, add: Vec<PathBuf>, remove: BTreeSet<usize>) {
        if let Some(opened) = &self.opened
            && let Some(format) = opened.listing.writable
        {
            self.start(
                ctx,
                Job::Edit {
                    path: opened.path.clone(),
                    format,
                    encrypted: opened.listing.encrypted,
                    password: opened.password.clone(),
                    add,
                    remove,
                },
                opened.listing.encrypted && opened.password.is_empty(),
            );
        }
    }

    fn create_archive(&mut self, ctx: &Context) {
        let draft = &self.draft;
        let extension = draft.format.extension();
        let name = if draft.sources.len() == 1 {
            draft.sources[0]
                .file_stem()
                .unwrap_or_default()
                .to_string_lossy()
                .to_string()
        } else {
            "Nuovo archivio".to_owned()
        };
        let Some(mut destination) = rfd::FileDialog::new()
            .set_title("Salva il nuovo archivio")
            .add_filter(draft.format.label(), &[extension])
            .set_file_name(format!("{name}.{extension}"))
            .save_file()
        else {
            return;
        };
        if !destination
            .extension()
            .is_some_and(|value| value.eq_ignore_ascii_case(extension))
        {
            let mut filename = destination.file_name().unwrap_or_default().to_owned();
            filename.push(format!(".{extension}"));
            destination.set_file_name(filename);
        }
        self.start(
            ctx,
            Job::Create {
                paths: draft.sources.clone(),
                destination,
                format: draft.format,
                level: draft.level,
                password: if draft.protect && draft.format == Format::Zip {
                    draft.password.clone()
                } else {
                    String::new()
                },
            },
            false,
        );
    }

    fn input(&mut self, ctx: &Context) {
        if self.pending.is_some() || self.dialog.is_some() {
            return;
        }
        if let Some(launch) = self.initial.take() {
            match launch {
                Launch::Home => {}
                Launch::Open(path) => self.action(ctx, Action::Open(path)),
                Launch::ExtractHere {
                    archive,
                    destination,
                } => self.start(
                    ctx,
                    Job::ExtractHere {
                        path: archive,
                        password: String::new(),
                        destination,
                    },
                    false,
                ),
                Launch::ExtractTo {
                    archive,
                    destination,
                } => {
                    let destination = destination
                        .unwrap_or_else(|| ExtractOptions::next_to(&archive).destination);
                    self.start(
                        ctx,
                        Job::Open {
                            path: archive,
                            password: String::new(),
                            then_extract: Some(destination),
                        },
                        false,
                    );
                }
                Launch::Compress(paths) => {
                    self.page = Page::Create;
                    self.add_to_draft(paths);
                }
                Launch::CompressZip(paths) => self.start(
                    ctx,
                    Job::CompressZip {
                        paths,
                        password: String::new(),
                    },
                    false,
                ),
            }
            return;
        }
        let dropped = ctx.input(|input| {
            input
                .raw
                .dropped_files
                .iter()
                .filter_map(|file| file.path.clone())
                .collect::<Vec<_>>()
        });
        if !dropped.is_empty() {
            let is_archive = dropped.len() == 1
                && dropped[0].is_file()
                && dropped[0]
                    .extension()
                    .and_then(|value| value.to_str())
                    .is_some_and(|value| {
                        EXTENSIONS
                            .iter()
                            .any(|extension| value.eq_ignore_ascii_case(extension))
                    });
            if is_archive && self.page != Page::Create {
                self.action(ctx, Action::Open(dropped[0].clone()));
            } else {
                self.page = Page::Create;
                self.add_to_draft(dropped);
            }
            return;
        }
        if ctx.input_mut(|input| input.consume_key(egui::Modifiers::COMMAND, egui::Key::O)) {
            self.action(ctx, Action::PickArchive);
        } else if ctx.input_mut(|input| input.consume_key(egui::Modifiers::COMMAND, egui::Key::N)) {
            self.action(ctx, Action::Create);
        }
    }

    fn rail(&mut self, ctx: &Context) {
        let mut action = None;
        egui::SidePanel::left("navigazione")
            .exact_width(226.0)
            .resizable(false)
            .frame(egui::Frame::new().fill(RAIL))
            .show(ctx, |ui| {
                let area = ui.max_rect();
                ui.set_min_height(area.height());
                let top = area.left_top();
                design::brand(ui.painter(), top + vec2(23.0, 25.0));
                ui.painter().line_segment(
                    [top + vec2(22.0, 87.0), top + vec2(203.0, 87.0)],
                    Stroke::new(1.0_f32, Color32::from_rgb(63, 53, 89)),
                );

                let rows = [
                    (
                        "Panoramica",
                        Icon::Home,
                        self.page == Page::Home,
                        Action::Home,
                    ),
                    (
                        "Apri archivio",
                        Icon::Folder,
                        self.page == Page::Archive,
                        Action::PickArchive,
                    ),
                    (
                        "Nuovo archivio",
                        Icon::Plus,
                        self.page == Page::Create,
                        Action::Create,
                    ),
                ];
                for (i, (title, glyph, selected, next)) in rows.into_iter().enumerate() {
                    let rect = Rect::from_min_size(
                        top + vec2(15.0, 110.0 + 51.0 * i as f32),
                        vec2(196.0, 44.0),
                    );
                    if design::button(ui, rect, title, glyph, ButtonStyle::Navigation { selected })
                        .clicked()
                    {
                        action = Some(next);
                    }
                }

                let info = Rect::from_min_size(
                    pos2(area.left() + 16.0, area.bottom() - 128.0),
                    vec2(194.0, 102.0),
                );
                design::panel(
                    ui.painter(),
                    info,
                    13,
                    Color32::from_rgb(43, 35, 72),
                    Color32::from_rgb(69, 56, 103),
                );
                let mask = Rect::from_min_size(info.min + vec2(12.0, 12.0), Vec2::splat(28.0));
                ui.painter()
                    .rect_filled(mask, 8, Color32::from_rgb(70, 53, 118));
                design::icon(
                    ui.painter(),
                    mask.shrink(5.5),
                    Icon::Shield,
                    Color32::from_rgb(205, 182, 255),
                );
                design::text(
                    ui.painter(),
                    info.min + vec2(48.0, 26.0),
                    Align2::LEFT_CENTER,
                    "Privacy",
                    15.0,
                    WHITE,
                );
                design::text(
                    ui.painter(),
                    info.min + vec2(13.0, 56.0),
                    Align2::LEFT_CENTER,
                    "I file restano sul computer.",
                    13.0,
                    RAIL_MUTED,
                );
                design::text(
                    ui.painter(),
                    info.min + vec2(13.0, 77.0),
                    Align2::LEFT_CENTER,
                    "Telemetria assente",
                    12.0,
                    Color32::from_rgb(209, 195, 247),
                );
            });
        if let Some(action) = action {
            self.action(ctx, action);
        }
    }

    fn header(ui: &mut Ui, title: &str, subtitle: &str) {
        let title_width = ui.available_width() - 115.0 - ui.spacing().item_spacing.x;
        ui.horizontal(|ui| {
            ui.allocate_ui_with_layout(
                vec2(title_width.max(80.0), 41.0),
                egui::Layout::left_to_right(egui::Align::Center),
                |ui| {
                    ui.add(
                        egui::Label::new(RichText::new(title).size(34.0).strong().color(INK))
                            .truncate(),
                    )
                    .on_hover_text(title);
                },
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let (bounds, _) = ui.allocate_exact_size(vec2(115.0, 28.0), Sense::hover());
                design::status_pill(ui.painter(), bounds);
            });
        });
        ui.label(RichText::new(subtitle).size(15.5).color(MUTED));
    }

    fn home(&mut self, ui: &mut Ui, ctx: &Context) {
        Self::header(
            ui,
            "I tuoi archivi",
            "Uno spazio per comprimere, esplorare ed estrarre i tuoi file.",
        );
        ui.add_space(19.0);

        let width = ui.available_width();
        let wide = width >= 600.0;
        let (hero, _) = ui.allocate_exact_size(vec2(width, 261.0), Sense::hover());
        let dragging = ctx.input(|input| !input.raw.hovered_files.is_empty());
        design::panel(
            ui.painter(),
            hero,
            19,
            WHITE,
            if dragging { ACCENT } else { BORDER },
        );
        let art_width = if wide {
            (hero.width() * 0.39).clamp(231.0, 326.0)
        } else {
            147.0
        };
        let art = Rect::from_min_max(
            pos2(hero.right() - art_width - 12.0, hero.top() + 12.0),
            hero.right_bottom() - vec2(12.0, 12.0),
        );
        ui.painter().rect_filled(
            art,
            14,
            if dragging {
                Color32::from_rgb(232, 220, 254)
            } else {
                Color32::from_rgb(244, 238, 255)
            },
        );
        design::hero_art(ui.painter(), art);

        let x = if wide { 29.0 } else { 20.0 };
        let anchor = hero.min + vec2(x, 26.0);
        let emblem = Rect::from_min_size(anchor, Vec2::splat(36.0));
        ui.painter().rect_filled(emblem, 10, TINT);
        design::icon(ui.painter(), emblem.shrink(7.5), Icon::Folder, ACCENT);
        design::text(
            ui.painter(),
            anchor + vec2(0.0, 61.0),
            Align2::LEFT_CENTER,
            "Apri un archivio",
            if wide { 29.0 } else { 25.0 },
            INK,
        );
        design::text(
            ui.painter(),
            anchor + vec2(0.0, 94.0),
            Align2::LEFT_CENTER,
            "Trascina un file qui oppure scegli",
            14.5,
            MUTED,
        );
        design::text(
            ui.painter(),
            anchor + vec2(0.0, 113.0),
            Align2::LEFT_CENTER,
            "un archivio dal computer.",
            14.5,
            MUTED,
        );
        let open = Rect::from_min_size(anchor + vec2(0.0, 137.0), vec2(156.0, 42.0));
        if design::button(
            ui,
            open,
            "Scegli un file",
            Icon::Folder,
            ButtonStyle::Primary,
        )
        .clicked()
        {
            self.action(ctx, Action::PickArchive);
        }
        design::text(
            ui.painter(),
            anchor + vec2(0.0, 204.0),
            Align2::LEFT_CENTER,
            "ZIP  ·  7Z  ·  RAR  ·  TAR  ·  GZ",
            12.5,
            MUTED,
        );

        ui.add_space(25.0);
        let mut selected = None;
        ui.horizontal(|ui| {
            ui.label(RichText::new("Archivi recenti").size(21.0).strong());
            if !self.recent.is_empty() {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.small_button("Svuota elenco").clicked() {
                        self.recent.clear();
                    }
                });
            }
        });
        let recent = &self.recent;
        design::card_frame().show(ui, |ui| {
            ui.set_width(ui.available_width());
            if recent.is_empty() {
                ui.horizontal(|ui| {
                    let (mark, _) = ui.allocate_exact_size(Vec2::splat(42.0), Sense::hover());
                    ui.painter().rect_filled(mark, 10, TINT);
                    design::icon(ui.painter(), mark.shrink(10.0), Icon::Clock, ACCENT);
                    ui.vertical(|ui| {
                        ui.label(RichText::new("Nessun archivio recente").size(15.0).strong());
                        ui.label(
                            RichText::new("Qui ritrovi i file aperti durante questa sessione.")
                                .color(MUTED)
                                .size(13.0),
                        );
                    });
                });
            } else {
                for (i, archive) in recent.iter().enumerate() {
                    if i != 0 {
                        ui.separator();
                    }
                    let (row, response) =
                        ui.allocate_exact_size(vec2(ui.available_width(), 39.0), Sense::click());
                    if response.hovered() {
                        ui.painter().rect_filled(row, 7, TINT);
                    }
                    let center = row.center().y;
                    let mark =
                        Rect::from_center_size(pos2(row.left() + 14.0, center), Vec2::splat(19.0));
                    design::icon(ui.painter(), mark, Icon::Archive, ACCENT);
                    design::text(
                        ui.painter(),
                        pos2(row.left() + 33.0, center),
                        Align2::LEFT_CENTER,
                        &name(archive),
                        15.0,
                        INK,
                    );
                    design::icon(
                        ui.painter(),
                        Rect::from_center_size(pos2(row.right() - 14.0, center), Vec2::splat(16.0)),
                        Icon::Arrow,
                        MUTED,
                    );
                    if response
                        .on_hover_text(archive.display().to_string())
                        .clicked()
                    {
                        selected = Some(archive.clone());
                    }
                }
            }
        });
        if let Some(path) = selected {
            self.action(ctx, Action::Open(path));
        }
        ui.add_space(15.0);
        let ctrl = if cfg!(target_os = "macos") {
            "⌘"
        } else {
            "Ctrl+"
        };
        ui.label(
            RichText::new(format!(
                "{ctrl}O  Apri archivio     {ctrl}N  Nuovo archivio"
            ))
            .size(12.0)
            .color(MUTED),
        );
    }

    fn create_page(&mut self, ui: &mut Ui, ctx: &Context) {
        Self::header(
            ui,
            "Nuovo archivio",
            "Riunisci file e cartelle in un archivio compresso.",
        );
        ui.add_space(19.0);
        let mut action = None;
        design::card_frame().show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(RichText::new("Contenuto").size(21.0).strong());
            ui.horizontal_wrapped(|ui| {
                for (title, glyph, next) in [
                    ("Aggiungi file", Icon::Plus, Action::AddFiles),
                    ("Aggiungi cartella", Icon::Folder, Action::AddFolder),
                ] {
                    let rect = ui.allocate_exact_size(vec2(166.0, 40.0), Sense::hover()).0;
                    if design::button(ui, rect, title, glyph, ButtonStyle::Secondary).clicked() {
                        action = Some(next);
                    }
                }
            });
            ui.separator();
            if self.draft.sources.is_empty() {
                ui.label(
                    RichText::new("Trascina qui file e cartelle o usa i pulsanti qui sopra.")
                        .color(MUTED),
                );
            } else {
                let mut remove = None;
                egui::ScrollArea::vertical()
                    .max_height(155.0)
                    .id_salt("fonti")
                    .show(ui, |ui| {
                        for (i, path) in self.draft.sources.iter().enumerate() {
                            ui.push_id(i, |ui| {
                                ui.horizontal(|ui| {
                                    let rect =
                                        ui.allocate_exact_size(Vec2::splat(18.0), Sense::hover()).0;
                                    design::icon(
                                        ui.painter(),
                                        rect,
                                        if path.is_dir() {
                                            Icon::Folder
                                        } else {
                                            Icon::File
                                        },
                                        ACCENT,
                                    );
                                    let room = (ui.available_width() - 115.0).max(75.0);
                                    ui.add_sized(
                                        [room, 25.0],
                                        egui::Label::new(name(path)).truncate(),
                                    )
                                    .on_hover_text(path.display().to_string());
                                    if ui.small_button("Rimuovi").clicked() {
                                        remove = Some(i);
                                    }
                                });
                            });
                        }
                    });
                if let Some(index) = remove {
                    self.draft.sources.remove(index);
                }
            }
        });
        if let Some(action) = action {
            self.action(ctx, action);
        }

        ui.add_space(12.0);
        let mut create = false;
        design::card_frame().show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(RichText::new("Opzioni").size(21.0).strong());
            ui.horizontal_wrapped(|ui| {
                ui.label("Formato");
                for format in [Format::Zip, Format::SevenZip] {
                    ui.selectable_value(&mut self.draft.format, format, format.label());
                }
                ui.add_space(11.0);
                ui.label("Compressione");
                egui::ComboBox::from_id_salt("compressione")
                    .selected_text(level_name(self.draft.level))
                    .show_ui(ui, |ui| {
                        for level in [0, 3, 5, 9] {
                            ui.selectable_value(&mut self.draft.level, level, level_name(level));
                        }
                    });
            });

            if self.draft.format == Format::Zip {
                ui.checkbox(&mut self.draft.protect, "Proteggi con password (AES-256)");
                if self.draft.protect {
                    ui.add(
                        egui::TextEdit::singleline(&mut self.draft.password)
                            .password(true)
                            .hint_text("Password dell'archivio")
                            .desired_width(270.0),
                    );
                }
            }

            ui.add_space(4.0);
            let ready = !self.draft.sources.is_empty()
                && !(self.draft.format == Format::Zip
                    && self.draft.protect
                    && self.draft.password.is_empty());
            ui.add_enabled_ui(ready, |ui| {
                let rect = ui.allocate_exact_size(vec2(166.0, 43.0), Sense::hover()).0;
                create = design::button(
                    ui,
                    rect,
                    "Crea archivio",
                    Icon::Archive,
                    ButtonStyle::Primary,
                )
                .clicked();
            });
        });
        if create {
            self.create_archive(ctx);
        }
    }

    fn archive_page(&mut self, ui: &mut Ui, ctx: &Context) {
        let Some(opened) = &mut self.opened else {
            return;
        };
        let label = name(&opened.path);
        let count = opened
            .listing
            .items
            .iter()
            .filter(|item| item.kind == Kind::File)
            .count();
        let size = opened
            .listing
            .items
            .iter()
            .fold(0_u64, |sum, item| sum.saturating_add(item.bytes));
        let description = format!(
            "{}  ·  {} file  ·  {}",
            opened.listing.format,
            count,
            size_label(size)
        );
        Self::header(ui, &label, &description);
        ui.add_space(14.0);

        let mut action = None;
        ui.horizontal_wrapped(|ui| {
            let extract_title = if opened.selected.is_empty() {
                "Estrai tutto"
            } else {
                "Estrai selezione"
            };
            let rect = ui.allocate_exact_size(vec2(164.0, 40.0), Sense::hover()).0;
            if design::button(ui, rect, extract_title, Icon::Extract, ButtonStyle::Primary)
                .clicked()
            {
                action = Some(Action::Extract);
            }
            let rect = ui.allocate_exact_size(vec2(110.0, 40.0), Sense::hover()).0;
            if design::button(ui, rect, "Verifica", Icon::Shield, ButtonStyle::Secondary).clicked()
            {
                action = Some(Action::Verify);
            }
            if opened.listing.writable.is_some() {
                ui.menu_button("Aggiungi", |ui| {
                    if ui.button("File…").clicked() {
                        ui.close();
                        action = Some(Action::AddFiles);
                    }
                    if ui.button("Cartella…").clicked() {
                        ui.close();
                        action = Some(Action::AddFolder);
                    }
                });
                ui.add_enabled_ui(!opened.selected.is_empty(), |ui| {
                    let rect = ui.allocate_exact_size(vec2(107.0, 40.0), Sense::hover()).0;
                    if design::button(ui, rect, "Elimina", Icon::Trash, ButtonStyle::Secondary)
                        .clicked()
                    {
                        action = Some(Action::Delete);
                    }
                });
            }
            ui.add_enabled_ui(opened.selected_file().is_some(), |ui| {
                let rect = ui.allocate_exact_size(vec2(125.0, 40.0), Sense::hover()).0;
                if design::button(ui, rect, "Anteprima", Icon::File, ButtonStyle::Secondary)
                    .clicked()
                {
                    action = Some(Action::Preview);
                }
            });
        });
        ui.add_space(13.0);

        design::card_frame().show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal_wrapped(|ui| {
                if !opened.folder.is_empty() {
                    let rect = ui.allocate_exact_size(vec2(101.0, 33.0), Sense::hover()).0;
                    if design::button(ui, rect, "Indietro", Icon::Back, ButtonStyle::Secondary)
                        .clicked()
                    {
                        opened.folder = opened
                            .folder
                            .rsplit_once('/')
                            .map_or(String::new(), |(parent, _)| parent.to_owned());
                        opened.selected.clear();
                    }
                }
                let folder = if opened.folder.is_empty() {
                    "Contenuto".to_owned()
                } else {
                    opened.folder.clone()
                };
                ui.label(RichText::new(folder).size(17.0).strong());
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let rect = ui.allocate_exact_size(Vec2::splat(18.0), Sense::hover()).0;
                    design::icon(ui.painter(), rect, Icon::Search, MUTED);
                    ui.add(
                        egui::TextEdit::singleline(&mut opened.query)
                            .hint_text("Cerca nella cartella")
                            .desired_width(175.0),
                    );
                });
            });
            ui.separator();

            let rows = opened.rows();
            let all = !rows.is_empty()
                && rows.iter().all(|row| {
                    row.indices
                        .iter()
                        .all(|index| opened.selected.contains(index))
                });
            ui.horizontal(|ui| {
                let mut checked = all;
                if ui
                    .checkbox(&mut checked, "")
                    .on_hover_text("Seleziona tutte le voci mostrate")
                    .changed()
                {
                    if checked {
                        opened
                            .selected
                            .extend(rows.iter().flat_map(|row| row.indices.iter().copied()));
                    } else {
                        for index in rows.iter().flat_map(|row| &row.indices) {
                            opened.selected.remove(index);
                        }
                    }
                }
                ui.label(RichText::new("Nome").color(MUTED).size(13.0));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(RichText::new("Dimensione").color(MUTED).size(13.0));
                });
            });
            ui.separator();

            if rows.is_empty() {
                ui.label(
                    RichText::new(if opened.query.is_empty() {
                        "La cartella è vuota."
                    } else {
                        "Nessun risultato."
                    })
                    .color(MUTED),
                );
            }
            let max_rows = (ctx.content_rect().height() - 308.0).clamp(160.0, 560.0);
            let mut entered = None;
            let grid_width = ui.available_width();
            egui::ScrollArea::vertical()
                .id_salt("contenuto_archivio")
                .max_height(max_rows)
                .auto_shrink([false, false])
                .show_rows(ui, 36.0, rows.len(), |ui, range| {
                    for index in range {
                        let row = &rows[index];
                        let mut checked = row
                            .indices
                            .iter()
                            .all(|index| opened.selected.contains(index));
                        ui.push_id(index, |ui| {
                            ui.horizontal(|ui| {
                                if ui
                                    .checkbox(&mut checked, "")
                                    .on_hover_text(format!("Seleziona {}", row.label))
                                    .changed()
                                {
                                    if checked {
                                        opened.selected.extend(row.indices.iter().copied());
                                    } else {
                                        for index in &row.indices {
                                            opened.selected.remove(index);
                                        }
                                    }
                                }

                                let (bounds, response) = ui.allocate_exact_size(
                                    vec2((grid_width - 30.0).max(120.0), 36.0),
                                    Sense::click(),
                                );
                                if checked || response.hovered() {
                                    ui.painter().rect_filled(bounds, 7, TINT);
                                }
                                let center_y = bounds.center().y;
                                let mark = Rect::from_center_size(
                                    pos2(bounds.left() + 13.0, center_y),
                                    Vec2::splat(18.0),
                                );
                                design::icon(
                                    ui.painter(),
                                    mark,
                                    if row.folder {
                                        Icon::Folder
                                    } else if row.encrypted {
                                        Icon::Lock
                                    } else {
                                        Icon::File
                                    },
                                    ACCENT,
                                );
                                let text_bounds = Rect::from_min_max(
                                    bounds.left_top() + vec2(29.0, 0.0),
                                    bounds.right_bottom() - vec2(100.0, 0.0),
                                );
                                let clip = ui.painter().with_clip_rect(text_bounds);
                                design::text(
                                    &clip,
                                    text_bounds.left_center(),
                                    Align2::LEFT_CENTER,
                                    &row.label,
                                    14.5,
                                    INK,
                                );
                                design::text(
                                    ui.painter(),
                                    pos2(bounds.right() - 10.0, center_y),
                                    Align2::RIGHT_CENTER,
                                    &if row.folder {
                                        "Cartella".to_owned()
                                    } else if row.special {
                                        "Speciale".to_owned()
                                    } else {
                                        size_label(row.bytes)
                                    },
                                    13.0,
                                    MUTED,
                                );
                                let response = response.on_hover_text(&row.label);
                                if response.clicked() {
                                    if row.folder {
                                        entered = Some(row.label.clone());
                                    } else if row.indices.len() == 1 && !row.special {
                                        opened.selected.clone_from(&row.indices);
                                    }
                                }
                                if response.double_clicked()
                                    && !row.folder
                                    && !row.special
                                    && row.indices.len() == 1
                                {
                                    opened.selected.clone_from(&row.indices);
                                    action = Some(Action::Preview);
                                }
                            });
                        });
                    }
                });
            if let Some(folder) = entered {
                if !opened.folder.is_empty() {
                    opened.folder.push('/');
                }
                opened.folder.push_str(&folder);
                opened.query.clear();
                opened.selected.clear();
            }
        });
        if let Some(action) = action {
            self.action(ctx, action);
        }
    }

    fn dialogs(&mut self, ctx: &Context) {
        let Some(mut dialog) = self.dialog.take() else {
            return;
        };
        let mut close = false;
        let mut apply = false;
        let response = egui::Modal::new(egui::Id::new("finestra_operazione"))
            .frame(design::card_frame())
            .show(ctx, |ui| {
                ui.set_min_width(365.0);
                ui.set_max_width(570.0);
                match &mut dialog {
                    Dialog::Extraction(options) => {
                        ui.heading("Estrai i file");
                        if let Some(opened) = &self.opened {
                            let description = if opened.selected.is_empty() {
                                "Tutto il contenuto".to_owned()
                            } else {
                                format!("{} voci selezionate", opened.selected.len())
                            };
                            ui.label(RichText::new(description).color(MUTED));
                        }
                        ui.horizontal(|ui| {
                            ui.label("Destinazione");
                            if ui.button("Scegli cartella…").clicked()
                                && let Some(path) = rfd::FileDialog::new()
                                    .set_title("Destinazione di estrazione")
                                    .set_directory(&options.destination)
                                    .pick_folder()
                            {
                                options.destination = path;
                            }
                        });
                        ui.add(egui::Label::new(options.destination.display().to_string()).wrap());
                        ui.checkbox(
                            &mut options.subfolder,
                            "Crea una sottocartella con il nome dell'archivio",
                        );
                        ui.checkbox(
                            &mut options.keep_folders,
                            "Mantieni la struttura delle cartelle",
                        );
                        ui.horizontal(|ui| {
                            ui.label("File già presenti");
                            ui.selectable_value(&mut options.conflict, Conflict::Skip, "Salta");
                            ui.selectable_value(
                                &mut options.conflict,
                                Conflict::Replace,
                                "Sostituisci",
                            );
                        });
                        limits_editor(ui, &mut options.limits);
                        ui.separator();
                        ui.horizontal(|ui| {
                            close = ui.button("Annulla").clicked();
                            apply = ui
                                .button(RichText::new("Estrai").color(ACCENT).strong())
                                .clicked();
                        });
                    }
                    Dialog::Password {
                        input,
                        retry,
                        focus,
                        ..
                    } => {
                        ui.heading("Password dell'archivio");
                        if *retry {
                            ui.label(
                                RichText::new("La password inserita non ha aperto il contenuto.")
                                    .color(MUTED),
                            );
                        }
                        let field = ui.add(
                            egui::TextEdit::singleline(input)
                                .password(true)
                                .hint_text("Password"),
                        );
                        if *focus {
                            field.request_focus();
                            *focus = false;
                        }
                        let enter = ui.input(|input| input.key_pressed(egui::Key::Enter));
                        ui.horizontal(|ui| {
                            close = ui.button("Annulla").clicked();
                            let enabled = !input.is_empty();
                            let proceed = ui.add_enabled(
                                enabled,
                                egui::Button::new(RichText::new("Continua").color(ACCENT).strong()),
                            );
                            apply = enabled && (enter || proceed.clicked());
                        });
                    }
                    Dialog::Delete => {
                        ui.heading("Eliminare le voci selezionate?");
                        ui.label("Le voci saranno rimosse dall’archivio salvato.");
                        ui.horizontal(|ui| {
                            close = ui.button("Annulla").clicked();
                            apply = ui
                                .button(
                                    RichText::new("Elimina")
                                        .color(Color32::from_rgb(156, 38, 64))
                                        .strong(),
                                )
                                .clicked();
                        });
                    }
                    Dialog::Preview { title, text } => {
                        ui.heading(title.as_str());
                        ui.separator();
                        egui::ScrollArea::vertical()
                            .max_height(365.0)
                            .show(ui, |ui| {
                                ui.add(
                                    egui::Label::new(RichText::new(text.as_str()).monospace())
                                        .selectable(true)
                                        .wrap(),
                                );
                            });
                        close = ui.button("Chiudi").clicked();
                    }
                }
            });
        if apply {
            self.confirm(ctx, dialog);
        } else if !close && !response.should_close() {
            self.dialog = Some(dialog);
        }
    }

    /// Carries out what the user confirmed in `dialog`.
    fn confirm(&mut self, ctx: &Context, dialog: Dialog) {
        match dialog {
            Dialog::Extraction(mut options) => {
                options.limits = options.limits.bounded();
                self.limits = options.limits;
                if let Some(opened) = &self.opened {
                    self.start(
                        ctx,
                        Job::Extract {
                            path: opened.path.clone(),
                            password: opened.password.clone(),
                            selection: (!opened.selected.is_empty())
                                .then(|| opened.selected.clone()),
                            options,
                        },
                        opened.listing.encrypted && opened.password.is_empty(),
                    );
                }
            }
            Dialog::Password { mut job, input, .. } => {
                *job.password() = input;
                self.start(ctx, job, false);
            }
            Dialog::Delete => {
                if let Some(opened) = &self.opened {
                    self.edit(ctx, Vec::new(), opened.selected.clone());
                }
            }
            Dialog::Preview { .. } => {}
        }
    }

    fn notice(&mut self, ui: &mut Ui) {
        if let Some(pending) = &self.pending {
            ui.horizontal(|ui| {
                ui.spinner();
                ui.label(RichText::new(pending.label).color(MUTED));
            });
        } else if let Some((notice, error)) = &self.notice {
            let error = *error;
            let mut dismiss = false;
            ui.horizontal(|ui| {
                if !error {
                    let rect = ui.allocate_exact_size(Vec2::splat(17.0), Sense::hover()).0;
                    design::icon(ui.painter(), rect, Icon::Check, GREEN);
                }
                let color = if error {
                    Color32::from_rgb(156, 38, 64)
                } else {
                    GREEN
                };
                ui.label(RichText::new(notice).color(color));
                dismiss = ui.small_button("Chiudi").clicked();
            });
            if dismiss {
                self.notice = None;
            }
        }
    }
}

impl eframe::App for ProZip {
    fn update(&mut self, ctx: &Context, _frame: &mut eframe::Frame) {
        self.poll(ctx);
        self.input(ctx);
        self.rail(ctx);
        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .fill(BG)
                    .inner_margin(egui::Margin::symmetric(36, 31)),
            )
            .show(ctx, |ui| {
                egui::ScrollArea::vertical()
                    .id_salt("pagina")
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.set_min_width(ui.available_width());
                        self.notice(ui);
                        ui.add_enabled_ui(self.pending.is_none(), |ui| match self.page {
                            Page::Home => self.home(ui, ctx),
                            Page::Create => self.create_page(ui, ctx),
                            Page::Archive => self.archive_page(ui, ctx),
                        });
                    });
            });
        self.dialogs(ctx);
        if let Some(capture) = &mut self.capture {
            let error = self
                .notice
                .as_ref()
                .filter(|(_, error)| *error)
                .map(|(message, _)| message.as_str());
            capture.draw(ctx, error);
        }
    }
}

struct Row {
    label: String,
    folder: bool,
    special: bool,
    encrypted: bool,
    bytes: u64,
    indices: BTreeSet<usize>,
}

impl Opened {
    fn selected_file(&self) -> Option<&archive::Item> {
        if self.selected.len() != 1 {
            return None;
        }
        let index = *self.selected.first()?;
        self.listing
            .items
            .iter()
            .find(|item| item.index == index && item.kind == Kind::File)
    }

    fn rows(&self) -> Vec<Row> {
        let root = (!self.folder.is_empty()).then(|| format!("{}/", self.folder));
        let query = self.query.to_lowercase();
        let mut rows = BTreeMap::new();
        for item in &self.listing.items {
            let name = item.name.replace('\\', "/");
            let name = name.trim_start_matches("./").trim_end_matches('/');
            let name = if let Some(root) = &root {
                let Some(suffix) = name.strip_prefix(root) else {
                    continue;
                };
                suffix
            } else {
                name
            };
            let (label, folder) = if let Some((first, _)) = name.split_once('/') {
                if first.is_empty() {
                    (name, false)
                } else {
                    (first, true)
                }
            } else {
                (name, item.kind == Kind::Directory)
            };
            if label.is_empty() || (!query.is_empty() && !label.to_lowercase().contains(&query)) {
                continue;
            }
            let row = rows
                .entry((!folder, label.to_owned()))
                .or_insert_with(|| Row {
                    label: label.to_owned(),
                    folder,
                    special: false,
                    encrypted: false,
                    bytes: 0,
                    indices: BTreeSet::new(),
                });
            row.indices.insert(item.index);
            row.encrypted |= item.encrypted;
            row.special |= item.kind == Kind::Other;
            row.bytes = row.bytes.saturating_add(item.bytes);
        }
        rows.into_values().collect()
    }
}

const LIMITS_HINT: &str = " Se l'archivio è affidabile, puoi cambiare i limiti in «Limiti di sicurezza», \
     nella finestra Estrai.";

/// The collapsible "Safety limits" section of the extraction window. Every
/// field is bounded by the ranges in [`Limits`], so no value turns a
/// protection off.
fn limits_editor(ui: &mut Ui, limits: &mut Limits) {
    egui::CollapsingHeader::new("Limiti di sicurezza")
        .id_salt("limiti_sicurezza")
        .show(ui, |ui| {
            ui.label(
                RichText::new(
                    "Proteggono da archivi costruiti per riempire il disco. \
                     Valgono fino alla chiusura del programma.",
                )
                .color(MUTED),
            );
            egui::Grid::new("griglia_limiti")
                .num_columns(2)
                .spacing([12.0, 6.0])
                .show(ui, |ui| {
                    let mut total = limits.total_gib();
                    ui.label("Dimensione massima estratta");
                    if ui
                        .add(
                            egui::DragValue::new(&mut total)
                                .range(Limits::TOTAL_GIB)
                                .suffix(" GiB"),
                        )
                        .changed()
                    {
                        limits.set_total_gib(total);
                    }
                    ui.end_row();

                    ui.label("Rapporto di compressione massimo");
                    ui.add(
                        egui::DragValue::new(&mut limits.max_ratio)
                            .range(Limits::RATIO)
                            .suffix(":1"),
                    );
                    ui.end_row();

                    ui.label("Numero massimo di voci");
                    ui.add(egui::DragValue::new(&mut limits.max_entries).range(Limits::ENTRIES));
                    ui.end_row();

                    let mut reserve = limits.reserve_mib();
                    ui.label("Spazio libero da lasciare");
                    if ui
                        .add(
                            egui::DragValue::new(&mut reserve)
                                .range(Limits::RESERVE_MIB)
                                .suffix(" MiB"),
                        )
                        .changed()
                    {
                        limits.set_reserve_mib(reserve);
                    }
                    ui.end_row();
                });
            if ui
                .add_enabled(
                    *limits != Limits::default(),
                    egui::Button::new("Ripristina i valori predefiniti"),
                )
                .clicked()
            {
                *limits = Limits::default();
            }
        });
}

fn name(path: &Path) -> String {
    path.file_name()
        .unwrap_or(path.as_os_str())
        .to_string_lossy()
        .into_owned()
}

fn level_name(level: u8) -> &'static str {
    match level {
        0 => "Senza compressione",
        3 => "Rapida",
        9 => "Massima",
        _ => "Normale",
    }
}

fn size_label(bytes: u64) -> String {
    const UNITS: [&str; 5] = ["B", "KiB", "MiB", "GiB", "TiB"];
    let mut value = bytes as f64;
    let mut unit = 0;
    while value >= 1024.0 && unit < UNITS.len() - 1 {
        unit += 1;
        value /= 1024.0;
    }
    if unit == 0 {
        format!("{bytes} B")
    } else {
        format!("{value:.1} {}", UNITS[unit]).replace('.', ",")
    }
}

#[cfg(test)]
mod tests {
    use super::{Action, Dialog, EXTENSIONS, Launch, Page, ProZip};
    use crate::archive::{self, Format, Limits};
    use eframe::egui;
    use std::path::{Path, PathBuf};
    use std::time::{Duration, Instant};

    /// Runs the window's start-up request and waits for its background job,
    /// without drawing anything.
    fn launch(initial: Launch) -> ProZip {
        let ctx = egui::Context::default();
        let mut app = ProZip::new(None, initial);
        app.input(&ctx);
        let deadline = Instant::now() + Duration::from_secs(30);
        while app.pending.is_some() {
            assert!(Instant::now() < deadline, "the job did not finish");
            std::thread::sleep(Duration::from_millis(5));
            app.poll(&ctx);
        }
        app
    }

    /// Waits for the background job started by the last action.
    fn finish(app: &mut ProZip, ctx: &egui::Context) {
        let deadline = Instant::now() + Duration::from_secs(30);
        while app.pending.is_some() {
            assert!(Instant::now() < deadline, "the job did not finish");
            std::thread::sleep(Duration::from_millis(5));
            app.poll(ctx);
        }
    }

    fn scratch(name: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("proziphl-interface-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn sample_zip(dir: &Path) -> PathBuf {
        let input = dir.join("città.txt");
        std::fs::write(&input, "ciao").unwrap();
        let zip = dir.join("Prova è.zip");
        archive::create(&[input], &zip, Format::Zip, 5, "").unwrap();
        zip
    }

    #[test]
    fn extract_to_opens_the_archive_and_asks_for_the_destination() {
        let dir = scratch("extract-to");
        let zip = sample_zip(&dir);
        let app = launch(Launch::ExtractTo {
            archive: zip.clone(),
            destination: None,
        });
        assert!(app.page == Page::Archive);
        assert_eq!(app.opened.as_ref().map(|opened| &opened.path), Some(&zip));
        match &app.dialog {
            Some(Dialog::Extraction(options)) => {
                assert_eq!(options.destination, dir);
                assert!(options.subfolder);
            }
            _ => panic!("the extraction window is not shown"),
        }
        // Nothing is written before the user confirms.
        assert!(!dir.join("Prova è").exists());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn extract_to_suggests_the_given_destination() {
        let dir = scratch("extract-to-destination");
        let zip = sample_zip(&dir);
        let elsewhere = dir.join("Altrove");
        let app = launch(Launch::ExtractTo {
            archive: zip,
            destination: Some(elsewhere.clone()),
        });
        match &app.dialog {
            Some(Dialog::Extraction(options)) => assert_eq!(options.destination, elsewhere),
            _ => panic!("the extraction window is not shown"),
        }
        assert!(!elsewhere.exists());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn extract_here_uses_a_new_folder_next_to_the_archive_or_in_the_destination() {
        let dir = scratch("extract-here");
        let zip = sample_zip(&dir);
        let app = launch(Launch::ExtractHere {
            archive: zip.clone(),
            destination: None,
        });
        assert!(matches!(&app.notice, Some((_, false))));
        assert_eq!(
            std::fs::read_to_string(dir.join("Prova è").join("città.txt")).unwrap(),
            "ciao"
        );

        // A drag and drop onto another folder (Thunar): the new folder is
        // created there, and nothing else is written next to the archive.
        let dropped_on = dir.join("Foto 2026");
        std::fs::create_dir(&dropped_on).unwrap();
        let app = launch(Launch::ExtractHere {
            archive: zip,
            destination: Some(dropped_on.clone()),
        });
        assert!(matches!(&app.notice, Some((_, false))));
        assert!(app.page == Page::Archive);
        assert_eq!(
            std::fs::read_to_string(dropped_on.join("Prova è").join("città.txt")).unwrap(),
            "ciao"
        );
        let mut names: Vec<_> = std::fs::read_dir(&dir)
            .unwrap()
            .map(|entry| entry.unwrap().file_name())
            .collect();
        names.sort();
        assert_eq!(names, ["Foto 2026", "Prova è", "Prova è.zip", "città.txt"]);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn compress_zip_creates_the_archive_next_to_the_selection_and_shows_it() {
        let dir = scratch("compress-zip");
        let folder = dir.join("Foto 2026");
        std::fs::create_dir(&folder).unwrap();
        std::fs::write(folder.join("città.txt"), "ciao").unwrap();
        // An existing archive with the same name is left alone.
        std::fs::write(dir.join("Foto 2026.zip"), "vecchio").unwrap();
        let app = launch(Launch::CompressZip(vec![folder]));
        let created = dir.join("Foto 2026 (2).zip");
        assert!(matches!(&app.notice, Some((text, false)) if text.contains("Foto 2026 (2).zip")));
        assert!(app.page == Page::Archive);
        assert_eq!(
            app.opened.as_ref().map(|opened| &opened.path),
            Some(&created)
        );
        let names: Vec<_> = app
            .opened
            .as_ref()
            .unwrap()
            .listing
            .items
            .iter()
            .map(|item| item.name.clone())
            .collect();
        assert!(
            names.contains(&"Foto 2026/città.txt".to_owned()),
            "{names:?}"
        );
        assert_eq!(
            std::fs::read(dir.join("Foto 2026.zip")).unwrap(),
            b"vecchio"
        );

        // A selection that cannot be read: an error, and nothing is created.
        let app = launch(Launch::CompressZip(vec![dir.join("manca.txt")]));
        assert!(matches!(&app.notice, Some((_, true))));
        assert!(!dir.join("manca.zip").exists());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn chosen_limits_are_bounded_and_kept_for_the_next_extraction() {
        let dir = scratch("limits-kept");
        let zip = sample_zip(&dir);
        let ctx = egui::Context::default();
        let mut app = launch(Launch::ExtractTo {
            archive: zip,
            destination: None,
        });
        let Some(Dialog::Extraction(mut options)) = app.dialog.take() else {
            panic!("the extraction window is not shown");
        };
        assert_eq!(options.limits, Limits::default());
        options.limits.max_ratio = u64::MAX;
        options.limits.max_entries = 0;
        options.limits.set_total_gib(2);
        options.limits.set_reserve_mib(0);
        app.confirm(&ctx, Dialog::Extraction(options));
        finish(&mut app, &ctx);
        assert!(dir.join("Prova è").join("città.txt").exists());
        let expected = Limits {
            max_ratio: *Limits::RATIO.end(),
            max_entries: *Limits::ENTRIES.start(),
            max_total_bytes: 2 << 30,
            min_free_bytes: 0,
            ..Limits::default()
        };
        assert_eq!(app.limits, expected);

        app.action(&ctx, Action::Extract);
        match &app.dialog {
            Some(Dialog::Extraction(options)) => assert_eq!(options.limits, expected),
            _ => panic!("the extraction window is not shown"),
        }
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_limit_stop_explains_where_to_change_the_limits() {
        let dir = scratch("limits-hint");
        let zip = sample_zip(&dir);
        let mut reserve = Limits::default();
        reserve.set_reserve_mib(*Limits::RESERVE_MIB.end());
        if archive::available_space(&dir).is_none_or(|free| free >= reserve.min_free_bytes) {
            // The largest reserve fits on this disk: nothing to stop.
            std::fs::remove_dir_all(&dir).unwrap();
            return;
        }
        let ctx = egui::Context::default();
        let mut app = launch(Launch::ExtractTo {
            archive: zip,
            destination: None,
        });
        let Some(Dialog::Extraction(mut options)) = app.dialog.take() else {
            panic!("the extraction window is not shown");
        };
        options.limits = reserve;
        app.confirm(&ctx, Dialog::Extraction(options));
        finish(&mut app, &ctx);
        let (notice, error) = app.notice.clone().expect("no message shown");
        assert!(error);
        assert!(notice.contains("spazio su disco insufficiente"), "{notice}");
        assert!(notice.contains("«Limiti di sicurezza»"), "{notice}");
        assert!(!dir.join("Prova è").join("città.txt").exists());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn the_limits_section_draws_without_changing_the_values() {
        let ctx = egui::Context::default();
        let mut limits = Limits {
            max_ratio: 500,
            ..Limits::default()
        };
        for _ in 0..2 {
            let _ = ctx.run(egui::RawInput::default(), |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    let id = ui.make_persistent_id("limiti_sicurezza");
                    let mut state =
                        egui::collapsing_header::CollapsingState::load_with_default_open(
                            ctx, id, false,
                        );
                    state.set_open(true);
                    state.store(ctx);
                    super::limits_editor(ui, &mut limits);
                });
            });
        }
        assert_eq!(limits.max_ratio, 500);
    }

    #[test]
    fn open_does_not_show_the_extraction_window() {
        let dir = scratch("open");
        let zip = sample_zip(&dir);
        let app = launch(Launch::Open(zip));
        assert!(app.page == Page::Archive);
        assert!(app.dialog.is_none());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn extract_to_reports_an_archive_that_does_not_open() {
        let dir = scratch("extract-to-missing");
        let app = launch(Launch::ExtractTo {
            archive: dir.join("missing.zip"),
            destination: None,
        });
        assert!(app.dialog.is_none());
        assert!(matches!(&app.notice, Some((_, true))));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// The extensions listed in one `!macro NAME MACRO` block of the Windows
    /// installer script.
    fn installer_extensions(name: &str) -> Vec<&'static str> {
        let script = include_str!("../packaging/proziphl.nsi");
        let start = script
            .find(&format!("!macro {name} MACRO"))
            .unwrap_or_else(|| panic!("{name} missing from the installer"));
        script[start..]
            .lines()
            .skip(1)
            .take_while(|line| line.trim() != "!macroend")
            .map(|line| {
                line.trim()
                    .strip_prefix("!insertmacro ${MACRO} ")
                    .unwrap_or_else(|| panic!("unexpected line in {name}: {line}"))
            })
            .collect()
    }

    #[test]
    fn installer_offers_open_with_for_every_extension() {
        assert_eq!(installer_extensions("OPEN_WITH_EXTENSIONS"), EXTENSIONS);
    }

    #[test]
    fn installer_context_menu_covers_only_known_archive_extensions() {
        let menu = installer_extensions("CONTEXT_MENU_EXTENSIONS");
        assert!(menu.contains(&"zip") && menu.contains(&"7z"));
        for extension in &menu {
            assert!(EXTENSIONS.contains(extension), "{extension}");
        }
        for document in ["epub", "jar", "apk", "deb", "rpm", "iso"] {
            assert!(!menu.contains(&document), "{document}");
        }
    }
}
