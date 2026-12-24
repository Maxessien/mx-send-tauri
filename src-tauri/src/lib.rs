// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/

use crate::axum::AllowedFileList;
use axum_server::Handle;
use futures_util::lock::Mutex;
use std::net::SocketAddr;
use tokio::sync::RwLock;
use uuid::Uuid;

pub(crate) mod axum;
pub(crate) mod commands;
pub(crate) mod file_types;
pub(crate) mod handler;
pub mod utils;
pub(crate) mod websocket;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_os::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_android_external_storage::init())
        .plugin(tauri_plugin_safe_area_insets_css::init())
        .plugin(tauri_plugin_view::init())
        .invoke_handler(tauri::generate_handler![
            commands::create_conn_server,
            commands::disconnect_server,
            commands::list_files,
            commands::send_file,
            commands::save_file,
            commands::download_file_from_sender,
            commands::save_settings,
            commands::get_settings,
            commands::get_transferred,
            commands::save_transfer,
            commands::list_dir,
            commands::get_traverse_cache,
            commands::save_traverse_cache,
            commands::cancel_upload,
            commands::cancel_download,
            commands::get_transfer_path
        ])
        .manage(Mutex::new(AllowedFileList { list: Vec::new() }))
        .manage(Mutex::new(utils::SessionId(Uuid::new_v4())))
        .manage(Mutex::new(None::<Handle<SocketAddr>>))
        .manage(RwLock::new(utils::CancelOngoingUpload { val: false }))
        .manage(RwLock::new(utils::CancelOngoingDownload { val: false }))
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
