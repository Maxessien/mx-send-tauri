use std::{
    fs::File as StdFile, io::{BufReader, Error}, path::{Path, PathBuf},
};

use tokio::{
    fs::{File, create_dir_all}, io::{AsyncWriteExt},
};
use walkdir::DirEntry;

use tauri::Manager;

use crate::{transports::handler::FileType, utils::models::FileRes};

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

pub fn handle_duplicate_path(path: &PathBuf) -> Result<PathBuf, String> {
    if !path.exists() {
        return Ok(path.clone());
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

fn get_cache_path(file_type: &FileType) -> &'static str {
    match file_type {
        FileType::Audio => "audio_cache",
        FileType::Document => "document_cache",
        FileType::Image => "image_cache",
        FileType::Video => "video_cache",
    }
}

pub async fn save_traversal_result(
    dir: PathBuf,
    file_type: &FileType,
    result: &[FileRes],
) -> Result<(), Error> {
    let file_path = dir.join(format!("{}.json", get_cache_path(file_type)));
    let mut file = File::create(file_path).await?;
    let json_string = serde_json::to_string(result)?;

    file.write_all(json_string.as_bytes()).await?;
    file.flush().await?;

    Ok(())
}

pub fn load_traversal_cache(
    dir: PathBuf,
    file_type: &FileType,
) -> Result<Vec<FileRes>, Error> {
    let file_path = dir.join(format!("{}.json", get_cache_path(file_type)));
    let file = StdFile::open(file_path)?;
    let rdr = BufReader::new(file);

    let file_res: Vec<FileRes> = serde_json::from_reader(rdr)?;

    Ok(file_res)
}
