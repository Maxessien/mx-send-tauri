pub mod transports;
pub mod utils;

use axum_server::Handle;
use futures_util::lock::Mutex;
use std::{net::SocketAddr};
use tokio::sync::RwLock;
use uuid::Uuid;

use crate::{
    transports::webrtc::WebRTCInterface, utils::{
        commands, models::{CancelledTransfers, PausedTransfers, Server, SessionId},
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
            commands::get_transfer_path,
            commands::cancel_transfer,
            commands::connect_to_server,
            commands::send_file,
            commands::pause_transfer,
            commands::get_traversal_cache
        ])
        .manage(Mutex::new(SessionId(Uuid::new_v4())))
        .manage(Mutex::new(None::<Handle<SocketAddr>>))
        .manage(RwLock::new(PausedTransfers::new()))
        .manage(RwLock::new(CancelledTransfers::new()))
        .manage(RwLock::new(Server {is_active: false, ip_addr: None, port: None}))
        .manage(RwLock::new(None::<WebRTCInterface>))
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
