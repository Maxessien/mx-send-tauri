use std::{path::PathBuf, time::Duration};
use tauri::Manager;
use tokio::{fs::{File, create_dir_all}, sync::RwLock, time};

use crate::utils::models::PausedTransfers;

#[cfg(target_os = "android")]
pub fn get_dirs(_app: &tauri::AppHandle) -> [PathBuf; 4] {
    let dirs = [
        PathBuf::from("/storage/emulated/0/Download"),
        PathBuf::from("/storage/emulated/0/Movies"),
        PathBuf::from("/storage/emulated/0/Pictures"),
        PathBuf::from("/storage/emulated/0/Music"),
    ];
    dirs
}

#[cfg(target_os = "android")]
pub fn get_home_dir(_app: &tauri::AppHandle) -> PathBuf {
    PathBuf::from("/storage/emulated/0")
}

#[cfg(not(target_os = "android"))]
pub fn get_home_dir(app: &tauri::AppHandle) -> PathBuf {
    app.path().home_dir().unwrap_or_else(|_| PathBuf::from("."))
}

#[cfg(not(target_os = "android"))]
pub fn get_dirs(app: &tauri::AppHandle) -> [PathBuf; 4] {
    let path = app.path();
    let home = path.home_dir().unwrap_or_else(|_| PathBuf::from("."));
    [
        path.download_dir()
            .unwrap_or_else(|_| home.join("Downloads")),
        path.video_dir().unwrap_or_else(|_| home.join("Videos")),
        path.picture_dir().unwrap_or_else(|_| home.join("Pictures")),
        path.audio_dir().unwrap_or_else(|_| home.join("Music")),
    ]
}

pub async fn get_file_path(app: &tauri::AppHandle, file: &str) -> Result<(PathBuf, bool), String> {
    let mut was_created = false;
    let path = match app.path().app_data_dir() {
        Ok(p) => p,
        Err(_) => return Err("Couldn't resolve app data dir".to_string()),
    };
    let file_path = path.join(file);
    if !file_path.exists() {
        match create_dir_all(&path).await {
            Ok(_) => {}
            Err(_) => return Err("Couldn't create path".to_string()),
        };
        File::create_new(&file_path)
            .await
            .map_err(|_| "Couldn't create file".to_string())?;
        was_created = true;
    }
    Ok((file_path, was_created))
}

pub async fn run_pause_loop(app: &tauri::AppHandle, tran_id: &str) {
    let state = app.state::<RwLock<PausedTransfers>>();
    while state.read().await.0.get(tran_id).is_some() {
        time::sleep(Duration::from_millis(300)).await;
    }
}