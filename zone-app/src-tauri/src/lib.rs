// ---------------------------------------------------------------------------
// ZONE — Tauri backend: the file-sorting engine exposed to the React UI.
// ---------------------------------------------------------------------------

use serde::Serialize;
use std::fs;
use std::path::{Path, PathBuf};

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

/// One line of output from a sorting run (sent to the React UI).
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LogLine {
    pub ok: bool,
    pub text: String,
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

/// Tauri command: sort `path`, or preview when `dry_run` is true.
#[tauri::command]
fn sort_folder_cmd(path: String, dry_run: bool) -> Result<Vec<LogLine>, String> {
    let dir = PathBuf::from(path.trim());
    if dir.as_os_str().is_empty() {
        return Err("No folder selected.".into());
    }
    if !dir.is_dir() {
        return Err("That path is not a folder.".into());
    }
    Ok(sort_folder(&dir, dry_run))
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![sort_folder_cmd])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
