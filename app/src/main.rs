use std::fs;
use std::path::{Path, PathBuf};

// ---------------------------------------------------------------------------
// ZONE — one-click file organizer.
//
// Two ways to run it:
//   zone.exe                         -> opens the GUI window
//   zone.exe sort <dir> [--dry-run]  -> command line mode
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq)]
enum Category {
    Images,
    Videos,
    Audio,
    Documents,
    Archives,
    Programs,
    Code,
}

impl Category {
    fn folder_name(self) -> &'static str {
        match self {
            Category::Images => "Images",
            Category::Videos => "Videos",
            Category::Audio => "Audio",
            Category::Documents => "Documents",
            Category::Archives => "Archives",
            Category::Programs => "Programs",
            Category::Code => "Code",
        }
    }

    fn extensions(self) -> &'static [&'static str] {
        match self {
            Category::Images => &[
                "jpg", "jpeg", "png", "gif", "webp", "bmp", "svg", "ico", "tif", "tiff", "heic",
                "heif", "avif", "raw", "cr2", "nef", "dng", "psd",
            ],
            Category::Videos => &[
                "mp4", "mkv", "avi", "mov", "wmv", "flv", "webm", "m4v", "mpg", "mpeg", "3gp",
            ],
            Category::Audio => &[
                "mp3", "wav", "flac", "aac", "ogg", "oga", "m4a", "wma", "opus", "aiff", "mid",
            ],
            Category::Documents => &[
                "pdf", "doc", "docx", "xls", "xlsx", "ppt", "pptx", "txt", "md", "rtf", "odt",
                "ods", "odp", "csv", "epub", "mobi",
            ],
            Category::Archives => &[
                "zip", "rar", "7z", "tar", "gz", "bz2", "xz", "zst", "iso", "cab",
            ],
            Category::Programs => &[
                "exe", "msi", "appx", "msix", "apk", "deb", "rpm", "appimage", "bat", "cmd",
                "ps1", "lnk",
            ],
            Category::Code => &[
                "rs", "py", "js", "ts", "jsx", "tsx", "html", "css", "scss", "json", "toml",
                "yaml", "yml", "xml", "c", "cpp", "h", "hpp", "cs", "java", "go", "php", "sh",
                "sql", "ipynb",
            ],
        }
    }

    fn from_extension(ext: &str) -> Option<Category> {
        [
            Category::Images,
            Category::Videos,
            Category::Audio,
            Category::Documents,
            Category::Archives,
            Category::Programs,
            Category::Code,
        ]
        .into_iter()
        .find(|c| c.extensions().iter().any(|e| e.eq_ignore_ascii_case(ext)))
    }
}

/// One line of output from a sorting run.
struct LogLine {
    ok: bool,
    text: String,
}

/// Build a non-colliding destination path inside `target_dir`.
fn unique_dest(target_dir: &Path, file_name: &str) -> PathBuf {
    let dest = target_dir.join(file_name);
    if !dest.exists() {
        return dest;
    }
    let stem = Path::new(file_name)
        .file_stem()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| file_name.to_string());
    let ext = Path::new(file_name)
        .extension()
        .map(|e| format!(".{}", e.to_string_lossy()))
        .unwrap_or_default();
    let mut n = 1;
    loop {
        let candidate = target_dir.join(format!("{stem} ({n}){ext}"));
        if !candidate.exists() {
            return candidate;
        }
        n += 1;
    }
}

/// Sort the files (not folders) directly inside `dir`, grouped by type.
/// `dry_run` only reports what *would* happen.
fn sort_folder(dir: &Path, dry_run: bool) -> Vec<LogLine> {
    let mut log: Vec<LogLine> = Vec::new();

    let entries = match fs::read_dir(dir) {
        Ok(e) => e,
        Err(err) => {
            log.push(LogLine {
                ok: false,
                text: format!("Cannot open folder: {err}"),
            });
            return log;
        }
    };

    let mut files: Vec<PathBuf> = Vec::new();
    for entry in entries {
        match entry {
            Ok(e) => {
                let path = e.path();
                if path.is_file() {
                    files.push(path);
                }
            }
            Err(err) => log.push(LogLine {
                ok: false,
                text: format!("Skipping unreadable entry: {err}"),
            }),
        }
    }
    files.sort();

    let mut moved = 0usize;
    let mut skipped = 0usize;

    for file in files {
        let name = file
            .file_name()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_default();

        // Never sort the program itself.
        if name.eq_ignore_ascii_case("zone.exe") {
            skipped += 1;
            continue;
        }

        let ext = file
            .extension()
            .map(|e| e.to_string_lossy().to_lowercase())
            .unwrap_or_default();

        let Some(category) = Category::from_extension(&ext) else {
            skipped += 1;
            log.push(LogLine {
                ok: true,
                text: format!("left in place (unknown type): {name}"),
            });
            continue;
        };

        let target_dir = dir.join(category.folder_name());
        let dest = unique_dest(&target_dir, &name);
        let dest_name = dest
            .file_name()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_default();

        if dry_run {
            moved += 1;
            log.push(LogLine {
                ok: true,
                text: format!("[preview] {name}  ->  {}/{}", category.folder_name(), dest_name),
            });
            continue;
        }

        let result = if target_dir.exists() {
            fs::rename(&file, &dest)
        } else {
            fs::create_dir_all(&target_dir).and_then(|_| fs::rename(&file, &dest))
        };

        match result {
            Ok(()) => {
                moved += 1;
                log.push(LogLine {
                    ok: true,
                    text: format!("{name}  ->  {}/{}", category.folder_name(), dest_name),
                });
            }
            Err(err) => {
                skipped += 1;
                log.push(LogLine {
                    ok: false,
                    text: format!("FAILED: {name} ({err})"),
                });
            }
        }
    }

    let verb = if dry_run { "would move" } else { "moved" };
    log.push(LogLine {
        ok: true,
        text: format!("Done. {verb} {moved} file(s), left {skipped} in place."),
    });
    log
}

// ---------------------------------------------------------------------------
// GUI (egui / eframe)
// ---------------------------------------------------------------------------

// ---- palette (matches the landing page) ----
const BG: egui::Color32 = egui::Color32::from_rgb(10, 10, 12);
const CARD: egui::Color32 = egui::Color32::from_rgb(18, 18, 22);
const CARD_2: egui::Color32 = egui::Color32::from_rgb(13, 13, 16);
const LINE: egui::Color32 = egui::Color32::from_rgb(38, 38, 46);
const TXT: egui::Color32 = egui::Color32::from_rgb(235, 235, 238);
const DIM: egui::Color32 = egui::Color32::from_rgb(148, 148, 156);
const ACCENT: egui::Color32 = egui::Color32::from_rgb(120, 220, 160);
const ON_ACCENT: egui::Color32 = egui::Color32::from_rgb(4, 23, 12);
const RED: egui::Color32 = egui::Color32::from_rgb(255, 122, 122);

const CATEGORIES: [&str; 7] =
    ["Images", "Videos", "Audio", "Documents", "Archives", "Programs", "Code"];

/// Install nicer fonts (when available) and restyle everything to the
/// ZONE dark theme. Called once at startup.
fn apply_theme(ctx: &egui::Context) {
    use egui::{
        FontData, FontFamily, FontInsert, FontPriority, InsertFontFamily, Margin, Stroke, Vec2,
    };

    if let Ok(bytes) = std::fs::read("C:/Windows/Fonts/segoeui.ttf") {
        ctx.add_font(FontInsert::new(
            "Segoe UI",
            FontData::from_owned(bytes),
            vec![InsertFontFamily {
                family: FontFamily::Proportional,
                priority: FontPriority::Highest,
            }],
        ));
    }
    if let Ok(bytes) = std::fs::read("C:/Windows/Fonts/cascadiamono.ttf")
        .or_else(|_| std::fs::read("C:/Windows/Fonts/consola.ttf"))
    {
        ctx.add_font(FontInsert::new(
            "Cascadia Mono",
            FontData::from_owned(bytes),
            vec![InsertFontFamily {
                family: FontFamily::Monospace,
                priority: FontPriority::Highest,
            }],
        ));
    }

    ctx.global_style_mut(|style| {
        style.spacing.item_spacing = Vec2::new(10.0, 8.0);
        style.spacing.window_margin = Margin::same(0);
        let v = &mut style.visuals;
        v.dark_mode = true;
        v.window_fill = BG;
        v.panel_fill = BG;
        v.faint_bg_color = CARD;
        v.extreme_bg_color = CARD_2;
        v.hyperlink_color = ACCENT;
        v.selection.bg_fill = egui::Color32::from_rgb(36, 72, 51);
        v.error_fg_color = RED;
        v.widgets.noninteractive.bg_fill = CARD;
        v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, LINE);
        v.widgets.noninteractive.fg_stroke = Stroke::new(1.0, TXT);
        v.widgets.inactive.bg_fill = CARD;
        v.widgets.inactive.bg_stroke = Stroke::new(1.0, LINE);
        v.widgets.hovered.bg_fill = egui::Color32::from_rgb(27, 27, 33);
        v.widgets.hovered.bg_stroke = Stroke::new(1.0, egui::Color32::from_rgb(62, 62, 74));
        v.widgets.active.bg_fill = egui::Color32::from_rgb(34, 34, 42);
    });
}

pub struct ZoneApp {
    path: String,
    dry_run: bool,
    log: Vec<LogLine>,
    busy: bool,
    status: String,
}

impl ZoneApp {
    fn new() -> Self {
        Self {
            path: String::new(),
            dry_run: false,
            log: Vec::new(),
            busy: false,
            status: String::from("Pick a folder — or drop one anywhere in this window."),
        }
    }

    fn pick_folder(&mut self) {
        if let Some(folder) = rfd::FileDialog::new().pick_folder() {
            self.path = folder.to_string_lossy().to_string();
            self.status = format!("Selected: {}", self.path);
        }
    }

    fn run_sort(&mut self) {
        let dir = PathBuf::from(self.path.trim());
        if dir.as_os_str().is_empty() {
            self.status = String::from("No folder selected yet.");
            return;
        }
        if !dir.is_dir() {
            self.status = String::from("That path is not a folder.");
            return;
        }
        self.busy = true;
        self.log = sort_folder(&dir, self.dry_run);
        self.busy = false;
        self.status = String::from("Finished — see the activity log below.");
    }
}

impl eframe::App for ZoneApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        use egui::{Align, CornerRadius, Layout, Margin, RichText, Stroke, Vec2};

        // --- drag & drop: accept a dropped folder ---
        let dropped: Vec<PathBuf> = ui
            .ctx()
            .input(|i| i.raw.dropped_files.iter().map(|f| f.path().to_path_buf()).collect());
        if let Some(p) = dropped.into_iter().next() {
            if p.is_dir() {
                self.path = p.to_string_lossy().to_string();
                self.status = format!("Dropped folder: {}", self.path);
            }
        }
        let drop_hovered = ui.ctx().input(|i| !i.raw.hovered_files.is_empty());

        // --- header bar ---
        egui::Panel::top("header")
            .frame(
                egui::Frame::new()
                    .fill(BG)
                    .stroke(Stroke::new(1.0, LINE))
                    .inner_margin(Margin::symmetric(20, 13)),
            )
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    egui::Frame::new()
                        .fill(ACCENT)
                        .corner_radius(CornerRadius::same(9))
                        .inner_margin(Margin::symmetric(7, 3))
                        .show(ui, |ui| {
                            ui.label(RichText::new("Z").color(ON_ACCENT).strong().size(16.0));
                        });
                    ui.label(RichText::new("ZONE").strong().size(20.0));
                    ui.label(RichText::new("one-click file organizer").color(DIM).size(13.0));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(RichText::new("v1.0").color(DIM).size(12.5).monospace());
                    });
                });
            });

        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(BG))
            .show(ui, |ui| {
                egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.set_max_width(680.0);
                        ui.add_space(14.0);

                        // --- folder card (drop target) ---
                        egui::Frame::new()
                            .fill(CARD)
                            .stroke(Stroke::new(
                                if drop_hovered { 1.5 } else { 1.0 },
                                if drop_hovered { ACCENT } else { LINE },
                            ))
                            .corner_radius(CornerRadius::same(14))
                            .inner_margin(Margin::same(16))
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    ui.label(RichText::new("Folder").strong().size(15.0));
                                    ui.label(
                                        RichText::new("— drop one anywhere in this window")
                                            .color(DIM)
                                            .size(12.5),
                                    );
                                });
                                ui.add_space(8.0);
                                ui.horizontal(|ui| {
                                    let edit = egui::TextEdit::singleline(&mut self.path)
                                        .hint_text(
                                            RichText::new(r"C:\Users\you\Downloads").color(DIM),
                                        )
                                        .desired_width(f32::INFINITY);
                                    ui.add(edit);
                                    let browse = egui::Button::new(
                                        RichText::new("Browse…").size(13.5),
                                    )
                                    .min_size(Vec2::new(92.0, 26.0));
                                    if ui.add(browse).clicked() {
                                        self.pick_folder();
                                    }
                                });
                            });

                        // --- category chips ---
                        ui.add_space(12.0);
                        ui.horizontal_wrapped(|ui| {
                            for cat in CATEGORIES {
                                egui::Frame::new()
                                    .fill(egui::Color32::from_rgb(19, 26, 22))
                                    .stroke(Stroke::new(
                                        1.0,
                                        egui::Color32::from_rgb(42, 64, 52),
                                    ))
                                    .corner_radius(CornerRadius::same(8))
                                    .inner_margin(Margin::symmetric(10, 4))
                                    .show(ui, |ui| {
                                        ui.label(RichText::new(cat).color(ACCENT).size(12.5));
                                    });
                            }
                        });

                        ui.add_space(16.0);
                        // --- action row ---
                        ui.horizontal(|ui| {
                            let preview_label =
                                if self.dry_run { "Preview: ON" } else { "Preview: off" };
                            let preview = egui::Button::new(
                                RichText::new(preview_label)
                                    .size(13.5)
                                    .color(if self.dry_run { ACCENT } else { TXT }),
                            )
                            .fill(if self.dry_run {
                                egui::Color32::from_rgb(23, 34, 27)
                            } else {
                                CARD
                            })
                            .min_size(Vec2::new(118.0, 34.0));
                            if ui.add(preview).clicked() {
                                self.dry_run = !self.dry_run;
                                self.status = if self.dry_run {
                                    String::from("Preview mode — nothing will be moved.")
                                } else {
                                    String::from("Ready to sort.")
                                };
                            }
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                let label =
                                    if self.dry_run { "Run preview" } else { "Sort Files" };
                                let sort = egui::Button::new(
                                    RichText::new(label).strong().color(ON_ACCENT).size(15.0),
                                )
                                .fill(ACCENT)
                                .min_size(Vec2::new(150.0, 38.0));
                                if ui.add_enabled(!self.busy, sort).clicked() {
                                    self.run_sort();
                                }
                            });
                        });

                        // --- status line ---
                        ui.add_space(10.0);
                        ui.horizontal(|ui| {
                            ui.colored_label(ACCENT, RichText::new("●").size(9.0));
                            ui.label(RichText::new(&self.status).color(DIM).size(12.5));
                        });

                        // --- activity log ---
                        ui.add_space(16.0);
                        ui.horizontal(|ui| {
                            ui.label(RichText::new("Activity").strong().size(14.0));
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                let clear =
                                    egui::Button::new(RichText::new("Clear").size(12.0))
                                        .min_size(Vec2::new(60.0, 22.0));
                                if ui.add(clear).clicked() {
                                    self.log.clear();
                                }
                            });
                        });
                        ui.add_space(6.0);

                        egui::Frame::new()
                            .fill(CARD_2)
                            .stroke(Stroke::new(1.0, LINE))
                            .corner_radius(CornerRadius::same(12))
                            .inner_margin(Margin::same(12))
                            .show(ui, |ui| {
                                ui.set_min_height(170.0);
                                egui::ScrollArea::vertical()
                                    .id_salt("log")
                                    .auto_shrink([false, false])
                                    .show(ui, |ui| {
                                        if self.log.is_empty() {
                                            ui.add_space(52.0);
                                            ui.vertical_centered(|ui| {
                                                ui.label(
                                                    RichText::new("Nothing here yet")
                                                        .color(DIM)
                                                        .size(13.5),
                                                );
                                                ui.label(
                                                    RichText::new(
                                                        "Pick a folder and press Sort — every move shows up here.",
                                                    )
                                                    .color(egui::Color32::from_rgb(110, 110, 118))
                                                    .size(12.5),
                                                );
                                            });
                                        } else {
                                            for line in &self.log {
                                                let (color, mark) =
                                                    if line.text.starts_with("Done.") {
                                                        (ACCENT, "✓")
                                                    } else if line
                                                        .text
                                                        .starts_with("left in place")
                                                    {
                                                        (DIM, "·")
                                                    } else if !line.ok
                                                        || line.text.contains("FAILED")
                                                        || line.text.contains("Cannot")
                                                        || line.text.contains("Skipping")
                                                    {
                                                        (RED, "×")
                                                    } else {
                                                        (TXT, "→")
                                                    };
                                                ui.horizontal(|ui| {
                                                    ui.colored_label(
                                                        color,
                                                        RichText::new(mark).size(12.0),
                                                    );
                                                    ui.colored_label(
                                                        color,
                                                        RichText::new(&line.text)
                                                            .monospace()
                                                            .size(12.5),
                                                    );
                                                });
                                            }
                                        }
                                    });
                            });

                        ui.add_space(12.0);
                        ui.vertical_centered(|ui| {
                            ui.label(
                                RichText::new("ZONE never deletes or overwrites files.")
                                    .color(egui::Color32::from_rgb(105, 105, 113))
                                    .size(12.0),
                            );
                        });
                        ui.add_space(8.0);
                    });
            });
    }
}

fn main() -> eframe::Result {
    // CLI mode:  zone sort <dir> [--dry-run]
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().map(|a| a == "sort").unwrap_or(false) {
        let dir = args.get(1).cloned().unwrap_or_default();
        let dry_run = args.iter().any(|a| a == "--dry-run");
        if dir.is_empty() || !Path::new(&dir).is_dir() {
            eprintln!("usage: zone sort <folder> [--dry-run]");
            std::process::exit(1);
        }
        for line in sort_folder(Path::new(&dir), dry_run) {
            println!("{}", line.text);
        }
        return Ok(());
    }

    // GUI mode
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([700.0, 720.0])
            .with_min_inner_size([560.0, 560.0])
            .with_title("ZONE — file organizer"),
        ..Default::default()
    };
    eframe::run_native(
        "ZONE",
        options,
        Box::new(|cc| {
            apply_theme(&cc.egui_ctx);
            Ok(Box::new(ZoneApp::new()))
        }),
    )
}
