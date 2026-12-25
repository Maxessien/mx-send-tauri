pub mod transports;
pub mod utils;

use axum_server::Handle;
use futures_util::lock::Mutex;
use std::net::SocketAddr;
use tokio::sync::RwLock;
use uuid::Uuid;

use crate::{
    transports::{axum::AllowedFileList, webrtc::WebRTCInterface}, utils::{
        commands,
        models::{CancelOngoingDownload, CancelOngoingUpload, SessionId},
    },
};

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
            commands::list_dir,
            commands::cancel_upload,
            commands::cancel_download,
            commands::get_transfer_path
        ])
        .manage(Mutex::new(AllowedFileList { list: Vec::new() }))
        .manage(Mutex::new(SessionId(Uuid::new_v4())))
        .manage(Mutex::new(None::<Handle<SocketAddr>>))
        .manage(RwLock::new(CancelOngoingUpload { val: false }))
        .manage(RwLock::new(CancelOngoingDownload { val: false }))
        .manage(RwLock::new(None::<WebRTCInterface>))
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
