use std::path::{Path, PathBuf};

use tokio::fs::create_dir_all;
use walkdir::DirEntry;

use tauri::Manager;

use crate::transports::handler::FileType;


pub const AUDIO_EXTS: &[&str] = &[
    "mp3", "wav", "flac", "aac", "ogg", "wma", "m4a", "aiff", "aif", "mid", "midi", "amr", "ape",
    "au", "mka", "opus", "ra", "wavpack", "wv", "pcm", "dsd", "dff", "dsf",
];

pub const VIDEO_EXTS: &[&str] = &[
    "mp4", "mkv", "avi", "mov", "wmv", "webm", "flv", "mpg", "mpeg", "m4v", "3gp", "3g2", "vob",
    "ogv", "asf", "rm", "rmvb", "ts", "m2ts", "mts", "divx", "f4v", "qt",
];

pub const IMAGE_EXTS: &[&str] = &["jpg", "jpeg", "png", "gif", "webp"];

pub const DOCUMENT_EXTS: &[&str] = &[
    "pdf", "doc", "docx", "txt", "rtf", "odt", "pages", "wpd", "tex", "epub", "mobi", "azw",
    "azw3", "csv", "xls", "xlsx", "ods", "ppt", "pptx", "odp", "js", "py", "exe", "msi", "apk",
    "adb",
];

pub fn folder_name(file_type: &FileType) -> &'static str {
    match file_type {
        FileType::Audio => "audio",
        FileType::Document => "document",
        FileType::Image => "image",
        FileType::Video => "video",
    }
}

pub fn get_file_type(ext: &str) -> &'static str {
    if IMAGE_EXTS.contains(&ext) {
        "image"
    } else if VIDEO_EXTS.contains(&ext) {
        "video"
    } else if AUDIO_EXTS.contains(&ext) {
        "audio"
    } else {
        "document"
    }
}

pub fn parse_file_type(ftype: FileType) -> &'static str {
    match ftype {
        FileType::Audio => "audio",
        FileType::Video => "video",
        FileType::Image => "image",
        _ => "document",
    }
}

pub fn extensions_for(file_type: &FileType) -> Option<&'static [&'static str]> {
    match file_type {
        FileType::Audio => Some(AUDIO_EXTS),
        FileType::Image => Some(IMAGE_EXTS),
        FileType::Video => Some(VIDEO_EXTS),
        FileType::Document => Some(DOCUMENT_EXTS),
    }
}

pub fn matches_file_type(file_type: &FileType, entry: &DirEntry) -> bool {
    let extensions = match extensions_for(file_type) {
        Some(extensions) => extensions,
        None => return false,
    };

    let entry_ext = match entry.path().extension() {
        Some(val) => match val.to_str() {
            Some(ext) => ext.to_lowercase(),
            None => return false,
        },
        None => return false,
    };

    entry.path().is_file() && extensions.contains(&entry_ext.as_str())
}

#[cfg(target_os = "android")]
pub async fn get_save_dir(_app: &tauri::AppHandle) -> Result<PathBuf, String> {
    let path = PathBuf::from("/storage/emulated/0/MxSend");
    if path.exists() {
        return Ok(path);
    } else {
        if let Err(_) = create_dir_all(&path).await {
            return Err("Failed to create dir".to_string());
        } else {
            return Ok(path);
        };
    };
}

#[cfg(not(target_os = "android"))]
pub async fn get_save_dir(app: &tauri::AppHandle) -> Result<PathBuf, String> {
    let path = match app.path().home_dir() {
        Ok(buf) => buf,
        Err(_) => return Err("Failed to get home dir".to_string()),
    };

    let full_path = path.join("MxSend");
    if path.exists() {
        return Ok(full_path);
    } else {
        if let Err(_) = create_dir_all(&full_path).await {
            return Err("Failed to create dir".to_string());
        } else {
            return Ok(full_path);
        };
    };
}

pub fn handle_duplicate_path(path: PathBuf) -> Result<PathBuf, String> {
    if !path.exists() {
        return Ok(path);
    };

    // Extract the file name (without extension), and the extension
    let stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or("file");
    let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");
    let parent = path.parent().unwrap_or(Path::new(""));

    for i in 1..20 {
        let new_file_name = if ext.is_empty() {
            format!("{}({})", stem, i)
        } else {
            format!("{}({}).{}", stem, i, ext)
        };

        let new_path = parent.join(new_file_name);

        if !new_path.exists() {
            return Ok(new_path);
        };
    }

    Err("Path couldn't be allocated".to_string())
}
