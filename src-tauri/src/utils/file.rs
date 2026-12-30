use std::{
    ffi::OsString,
    fs::File as StdFile,
    io::{BufReader, Error},
    path::{Path, PathBuf},
};

use tokio::{
    fs::{File, create_dir_all},
    io::AsyncWriteExt,
};
use walkdir::DirEntry;

use tauri::Manager;

use crate::utils::models::{FileRes, FileType};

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

pub fn get_file_type(file_or_ext: &str) -> &'static str {
    let extension = Path::new(file_or_ext)
        .extension()
        .unwrap_or(&OsString::from(file_or_ext))
        .to_string_lossy()
        .to_string()
        .to_lowercase();

    if IMAGE_EXTS.contains(&extension.as_str()) {
        "image"
    } else if VIDEO_EXTS.contains(&extension.as_str()) {
        "video"
    } else if AUDIO_EXTS.contains(&extension.as_str()) {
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
pub async fn get_save_dir(
    _app: &tauri::AppHandle,
    sub_dir: Option<&str>,
) -> Result<PathBuf, String> {
    let path = PathBuf::from("/storage/emulated/0/MxSend");

    let full_path = match sub_dir {
        Some(sub) => path.join(sub),
        None => path,
    };

    if full_path.exists() {
        return Ok(full_path);
    } else {
        if let Err(_) = create_dir_all(&full_path).await {
            return Err("Failed to create dir".to_string());
        } else {
            return Ok(full_path);
        };
    };
}

#[cfg(not(target_os = "android"))]
pub async fn get_save_dir(
    app: &tauri::AppHandle,
    sub_dir: Option<&str>,
) -> Result<PathBuf, String> {
    let path = match app.path().home_dir() {
        Ok(buf) => buf,
        Err(_) => return Err("Failed to get home dir".to_string()),
    };

    let full_path = match sub_dir {
        Some(sub) => path.join("MxSend").join(sub),
        None => path.join("MxSend"),
    };

    if full_path.exists() {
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

pub fn load_traversal_cache(dir: PathBuf, file_type: &FileType) -> Result<Vec<FileRes>, Error> {
    let file_path = dir.join(format!("{}.json", get_cache_path(file_type)));
    let file = StdFile::open(file_path)?;
    let rdr = BufReader::new(file);

    let file_res: Vec<FileRes> = serde_json::from_reader(rdr)?;

    Ok(file_res)
}

pub fn sanitize_filename(input: &str) -> String {
    // 1. Extract only the final file component to block path traversal (e.g., "../../etc/passwd")
    // Replace backslashes first so Windows paths are also stripped on Unix systems
    let normalized = input.replace('\\', "/");
    let raw_name = Path::new(&normalized)
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("file");

    // 2. Split into stem and extension
    let path = Path::new(raw_name);
    let raw_stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or("");
    let raw_ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");

    // 3. Helper to strip illegal filesystem & control characters
    let clean_part = |s: &str| -> String {
        s.chars()
            .filter(|&c| {
                !c.is_control()
                    && !matches!(c, '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|')
            })
            .collect::<String>()
            .trim_matches(|c| c == '.' || c == ' ')
            .to_string()
    };

    let mut stem = clean_part(raw_stem);
    let ext = clean_part(raw_ext);

    // 4. Fallback if the filename was completely wiped out (e.g., "..." or "\0\0")
    if stem.is_empty() {
        stem = "unnamed_file".to_string();
    }

    // 5. Block Windows reserved device names (CON, PRN, NUL, COM1-9, LPT1-9)
    let upper = stem.to_uppercase();
    let is_windows_reserved = matches!(
        upper.as_str(),
        "CON"
            | "PRN"
            | "AUX"
            | "NUL"
            | "COM1"
            | "COM2"
            | "COM3"
            | "COM4"
            | "COM5"
            | "COM6"
            | "COM7"
            | "COM8"
            | "COM9"
            | "LPT1"
            | "LPT2"
            | "LPT3"
            | "LPT4"
            | "LPT5"
            | "LPT6"
            | "LPT7"
            | "LPT8"
            | "LPT9"
    );
    if is_windows_reserved {
        stem = format!("_{}", stem);
    }

    // 6. Enforce safe length limits (max 255 bytes total for ext4/NTFS/APFS)
    let max_stem_len = if ext.is_empty() {
        200
    } else {
        200usize.saturating_sub(ext.len() + 1)
    };
    let safe_stem: String = stem.chars().take(max_stem_len).collect();

    if ext.is_empty() {
        safe_stem
    } else {
        format!("{}.{}", safe_stem, ext)
    }
}
