use axum_server::Handle;
use futures_util::lock::Mutex;
use local_ip_address::local_ip;
use reqwest::Client;
use reqwest::header::{AUTHORIZATION, HeaderMap, HeaderValue};
use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, SystemTime};
use tauri::{AppHandle, Emitter, Manager};
use tokio::fs::{File, create_dir_all};
use tokio::io::AsyncReadExt;
use tokio::sync::RwLock;
use tokio::time::{self, Instant};
use tokio_util::bytes::BytesMut;
use uuid::Uuid;
use walkdir::WalkDir;
use webrtc::data_channel::{DataChannel, RTCDataChannelInit};

use crate::transports::axum::{self};
use crate::transports::webrtc::{PeerConnHandler, WebRTCInterface};
use crate::utils::file::{
    self, get_file_type, load_traversal_cache, sanitize_filename, save_traversal_result,
};
use crate::utils::helpers::{get_dirs, get_home_dir, run_pause_loop};
use crate::utils::models::*;

#[tauri::command]
pub async fn create_conn_server(
    app_handle: tauri::AppHandle,
    state: tauri::State<'_, Mutex<SessionId>>,
    webrtc_state: tauri::State<'_, RwLock<Option<WebRTCInterface>>>,
    server_state: tauri::State<'_, RwLock<Server>>,
) -> Result<CreateConnRes, String> {
    let mut id_state = state.lock().await;
    let id = Uuid::new_v4();
    id_state.0 = id.clone();
    drop(id_state);

    let server_state_lock = server_state.read().await;

    if let Some(ip) = server_state_lock.ip_addr.as_ref()
        && let Some(port) = server_state_lock.port.as_ref()
        && server_state_lock.is_active
    {
        return Ok(CreateConnRes {
            ip_address: ip.clone(),
            port: port.clone(),
            session_id: id,
        });
    }

    let port = match axum::create_server(app_handle.clone()).await {
        Ok(v) => v,
        Err(_) => {
            disconnect_server(app_handle).await?;
            return Err("Failed to create server".to_string());
        }
    };
    let mut webrtc_write_lock = webrtc_state.write().await;

    *webrtc_write_lock = Some(
        match WebRTCInterface::new(app_handle.clone(), Some(ConnectionRole::Sender)).await {
            Ok(wrtc) => wrtc,
            Err(_) => {
                drop(webrtc_write_lock);
                disconnect_server(app_handle).await?;
                return Err("Failed to create connection server".to_string());
            }
        },
    );

    drop(webrtc_write_lock);

    let ip = match local_ip() {
        Ok(addr) => addr.to_string(),
        Err(_) => {
            disconnect_server(app_handle).await?;
            return Err(String::from("No Ip address found"));
        }
    };

    {
        let mut write_lock = server_state.write().await;
        write_lock.is_active = true;
        write_lock.port = Some(port.clone());
        write_lock.ip_addr = Some(ip.clone());
    }

    let res = CreateConnRes {
        session_id: id,
        ip_address: ip,
        port,
    };

    Ok(res)
}

#[tauri::command]
pub async fn connect_to_server(
    webrtc_state: tauri::State<'_, RwLock<Option<WebRTCInterface>>>,
    app_handle: tauri::AppHandle,
    connect_info: CreateConnRes,
) -> Result<(), String> {
    let mut webrtc_write_lock = webrtc_state.write().await;

    *webrtc_write_lock = Some(
        match WebRTCInterface::new(app_handle.clone(), Some(ConnectionRole::Reciever)).await {
            Ok(wrtc) => wrtc,
            Err(_) => {
                drop(webrtc_write_lock);
                disconnect_server(app_handle).await?;
                return Err("Failed to create connection server".to_string());
            }
        },
    );

    let comm_channel;
    let req_body;
    let answer;

    if let Some(webrtc_interface) = webrtc_write_lock.as_ref() {
        comm_channel = webrtc_interface
            .peer_conn
            .create_data_channel(
                "Communication",
                Some(RTCDataChannelInit {
                    ordered: true,
                    ..RTCDataChannelInit::default()
                }),
            )
            .await
            .map_err(|_| "Couldn't create communication channel".to_string())?;

        let mut comm_lock = webrtc_interface.handler.comm_data_channel.write().await;
        *comm_lock = Some(comm_channel.clone());
        drop(comm_lock);

        let offer = webrtc_interface
            .peer_conn
            .create_offer(None)
            .await
            .map_err(|_| "Failed to create offer".to_string())?;

        webrtc_interface
            .peer_conn
            .set_local_description(offer.clone())
            .await
            .map_err(|_| "Couldn't set local desc".to_string())?;

        // Wait for ice gathering
        tokio::select! {
            _ = webrtc_interface.handler.cncln_token.cancelled()=> {},
            _ = tokio::time::sleep(Duration::from_millis(700))=> {
                return Err("ICE gathering timed out".to_string());
            }
        };

        req_body = MakeOfferReq { offer };
    } else {
        return Err("Failed to connect to server".to_string());
    };

    drop(webrtc_write_lock);

    let mut headers = HeaderMap::new();
    let auth_vlue =
        HeaderValue::from_str(&format!("Bearer {}", &connect_info.session_id.to_string()))
            .map_err(|_| "Failed to create header value")?;
    headers.insert(AUTHORIZATION, auth_vlue);

    answer = Client::new()
        .post(format!(
            "http://{}:{}/offer",
            connect_info.ip_address, connect_info.port
        ))
        .timeout(Duration::from_mins(5))
        .headers(headers)
        .json(&req_body)
        .send()
        .await
        .map_err(|_| "Failed to make offer".to_string())?
        .json::<MakeOfferRes>()
        .await
        .map_err(|_| "Failed to parse offer response".to_string())?
        .answer;

    if let Some(webrtc_interface) = webrtc_state.read().await.as_ref() {
        webrtc_interface
            .peer_conn
            .set_remote_description(answer)
            .await
            .map_err(|_| "Failed to set remote desc".to_string())?;

        PeerConnHandler::wait_for_channel(&comm_channel).await?;

        webrtc_interface
            .handler
            .poll_comm_channel(comm_channel)
            .await;
        Ok(())
    } else {
        return Err("Failed to connect".to_string());
    }
}

#[tauri::command]
pub async fn disconnect_server(app: tauri::AppHandle) -> Result<String, String> {
    {
        let state = app.state::<Mutex<Option<Handle<SocketAddr>>>>();
        let mut handle = state.lock().await;
        if let Some(h) = handle.take() {
            h.graceful_shutdown(Some(Duration::from_secs(1)));
        };
    }

    {
        let server_state = app.state::<RwLock<Server>>();
        let mut write_lock = server_state.write().await;
        write_lock.is_active = false;
        write_lock.port = None;
        write_lock.ip_addr = None;
    }

    {
        let paused_states = app.state::<RwLock<PausedTransfers>>();
        let mut write_lock = paused_states.write().await;
        write_lock.0.clear();
    }

    {
        let cancelled_states = app.state::<RwLock<CancelledTransfers>>();
        let mut write_lock = cancelled_states.write().await;
        write_lock.0.clear();
    }

    let state = app.state::<RwLock<Option<WebRTCInterface>>>();
    let mut write_lock = state.write().await;
    if let Some(webrtc_state) = write_lock.as_mut() {
        webrtc_state.reset(app.clone()).await;
    }

    *write_lock = None;

    drop(write_lock);

    Ok(String::from("Shutdown successful"))
}

#[tauri::command]
pub async fn get_traversal_cache(
    app_handle: tauri::AppHandle,
    file_type: FileType,
) -> Result<Vec<FileRes>, String> {
    let dir = app_handle
        .path()
        .app_data_dir()
        .map_err(|_| String::from("Failed to get app data dir"))?
        .join("cache");

    if !dir.exists() {
        create_dir_all(&dir)
            .await
            .map_err(|_| "Failed to create dir".to_string())?;
    }

    Ok(load_traversal_cache(dir, &file_type).map_err(|_| "Failed to load cache".to_string())?)
}

#[tauri::command]
pub async fn list_files(
    app_handle: tauri::AppHandle,
    file_type: FileType,
    mut extra_paths: Vec<PathBuf>,
) -> Result<Vec<FileRes>, String> {
    tauri::async_runtime::spawn(async move {
        let dirs = get_dirs(&app_handle);
        extra_paths.append(&mut dirs.to_vec());
        drop(dirs);
        let mut files: Vec<FileRes> = Vec::new();
        for dir in extra_paths {
            let walker = WalkDir::new(dir);
            let entries = walker.into_iter().filter_map(|e| e.ok()).filter(|e| {
                let not_hidden = !e.is_hidden();
                return file::matches_file_type(&file_type, e) && not_hidden;
            });

            for e in entries {
                let name = match e.file_name().to_str() {
                    Some(s) => s.to_string(),
                    None => "unknown".to_string(),
                };
                let size = match e.metadata() {
                    Ok(meta) => meta.len(),
                    Err(_) => 0,
                };
                let modified = e
                    .metadata()
                    .ok()
                    .and_then(|meta| meta.created().or_else(|_| meta.modified()).ok())
                    .unwrap_or(SystemTime::UNIX_EPOCH);

                files.push(FileRes {
                    file_name: name,
                    file_path: e.into_path(),
                    file_size: size,
                    last_modified: modified,
                    file_type: (match file_type {
                        FileType::Audio => "audio",
                        FileType::Document => "document",
                        FileType::Image => "image",
                        FileType::Video => "video",
                    })
                    .to_owned(),
                });
            }
        }

        if let Ok(dir) = app_handle.path().app_data_dir() {
            // Implement failure handling later
            let _ = save_traversal_result(dir.join("cache"), &file_type, &files).await;
        }

        Ok(files)
    })
    .await
    .map_err(|e| {
        println!("Failed to traverse dir {}", e.to_string());
        "Failed to traverse dir".to_string()
    })?
}

#[tauri::command]
pub async fn cancel_transfer(app: tauri::AppHandle, id: String, is_external: bool) -> () {
    let state = app.state::<RwLock<CancelledTransfers>>();
    let mut cancel = state.write().await;
    cancel.0.insert(id.clone(), is_external);

    let state = app.state::<RwLock<Option<WebRTCInterface>>>();
    if let Some(read_lock) = state.read().await.as_ref()
        && let Some(channel) = read_lock.handler.comm_data_channel.read().await.as_ref()
    {
        let ch_clone = channel.clone();
        let app_clone = app.clone();

        tokio::spawn(async move {
            PeerConnHandler::emit_state_update(
                id,
                TransferState::Cancelled,
                is_external,
                app_clone,
                ch_clone,
            )
            .await
        });
    }
}

#[tauri::command]
pub async fn pause_transfer(app: tauri::AppHandle, id: String, is_external: bool) -> () {
    let state = app.state::<RwLock<PausedTransfers>>();
    let mut cancel = state.write().await;
    let mut paused = true;
    if let Some(_) = cancel.0.get(&id) {
        cancel.0.remove(&id);
        paused = false
    } else {
        cancel.0.insert(id.clone(), is_external);
    }

    let state = app.state::<RwLock<Option<WebRTCInterface>>>();
    if let Some(read_lock) = state.read().await.as_ref()
        && let Some(channel) = read_lock.handler.comm_data_channel.read().await.as_ref()
    {
        let ch_clone = channel.clone();
        let app_clone = app.clone();

        let new_state = if paused {
            TransferState::Paused
        } else {
            TransferState::Resume
        };

        tokio::spawn(async move {
            PeerConnHandler::emit_state_update(id, new_state, is_external, app_clone, ch_clone)
                .await
        });
    }
}

#[tauri::command]
pub async fn list_dir(
    app: tauri::AppHandle,
    dir: Option<PathBuf>,
    include_files: Option<bool>,
) -> Result<DirList, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let path = match dir {
            Some(p) => p,
            None => get_home_dir(&app),
        };
        let show_file = match include_files {
            Some(b) => b,
            None => false,
        };
        let mut dir_list = DirList {
            folders: Vec::new(),
            files: Vec::new(),
        };
        let entries = WalkDir::new(path)
            .min_depth(1)
            .max_depth(1)
            .into_iter()
            .filter_map(|e| e.ok())
            .filter(|e| {
                let not_hidden = !e.is_hidden();
                if show_file {
                    return not_hidden;
                } else {
                    return not_hidden && e.file_type().is_dir();
                }
            });
        for e in entries {
            if e.file_type().is_dir() {
                let folder = FolderRes {
                    folder_name: e.file_name().to_string_lossy().into_owned(),
                    path: e.path().into(),
                };
                dir_list.folders.push(folder);
            } else if show_file && e.file_type().is_file() {
                let size = match e.metadata() {
                    Ok(meta) => meta.len(),
                    Err(_) => 0,
                };
                let clone = e.clone();

                let ext = match clone.path().extension() {
                    Some(str) => match str.to_str() {
                        Some(s) => s,
                        None => continue,
                    },
                    None => continue,
                };
                let modified = e
                    .metadata()
                    .ok()
                    .and_then(|meta| meta.created().or_else(|_| meta.modified()).ok())
                    .unwrap_or(SystemTime::UNIX_EPOCH);

                let file = FileRes {
                    file_name: e.file_name().to_string_lossy().into_owned(),
                    file_path: e.into_path(),
                    file_size: size,
                    file_type: get_file_type(ext).to_owned(),
                    last_modified: modified,
                };
                dir_list.files.push(file);
            };
        }
        Ok(dir_list)
    })
    .await
    .map_err(|e| format!("Thread operation failed: {}", e))?
}

#[tauri::command]
pub fn get_transfer_path(
    file_name: String,
    file_type: FileType,
    app: tauri::AppHandle,
) -> Result<PathBuf, String> {
    let file_name = sanitize_filename(&file_name);
    let home = get_home_dir(&app).join("MxSend");
    let path_dir: PathBuf = match file_type {
        FileType::Audio => home.join("audio"),
        FileType::Document => home.join("document"),
        FileType::Video => home.join("video"),
        FileType::Image => home.join("image"),
    };
    let path = path_dir.join(file_name);

    if path.exists() {
        Ok(path)
    } else {
        Err("File doesn't exist".to_string())
    }
}

// Reciever send file
#[tauri::command]
pub async fn send_file(app: AppHandle, file_info: FileRes) -> Result<(), String> {
    let state = app.state::<RwLock<Option<WebRTCInterface>>>();
    let mut wtr = state.write().await;
    let write_lock = match wtr.as_mut() {
        Some(lock) => lock,
        None => {
            return Err("No webrtc interface set".to_string());
        }
    };
    let comm_channel: Arc<dyn DataChannel>;

    let mut was_created = false;

    // Create communication data channel if none exist
    if let Some(ch) = write_lock
        .handler
        .clone()
        .comm_data_channel
        .read()
        .await
        .as_ref()
    {
        comm_channel = ch.clone();
    } else {
        let comm_data_channel = write_lock
            .peer_conn
            .create_data_channel(
                "Communication",
                Some(RTCDataChannelInit {
                    ordered: true,
                    ..RTCDataChannelInit::default()
                }),
            )
            .await
            .map_err(|_| String::from("Failed to create communication data channel"))?;

        PeerConnHandler::wait_for_channel(&comm_data_channel).await?;

        comm_channel = comm_data_channel.clone();

        let mut inn_lock = write_lock.handler.comm_data_channel.write().await;
        *inn_lock = Some(comm_data_channel);
        was_created = true;
    };
    drop(wtr);

    {
        if was_created && let Some(webrtc_interface) = state.read().await.as_ref() {
            webrtc_interface
                .handler
                .poll_comm_channel(comm_channel.clone())
                .await;
        }
    }

    let new_transfer = NewTransfer {
        transfer_id: Uuid::new_v4().to_string(),
        file_name: file_info.file_name,
        file_size: file_info.file_size,
        state: TransferState::Pending,
        is_incoming: false,
    };

    let serialized = serde_json::to_string(&CommMessage::NewTransferMsg(new_transfer.clone()))
        .map_err(|_| "Failed to serialize comm msg")?;

    let rdr = state.read().await;

    let read_lock = match rdr.as_ref() {
        Some(lock) => lock,
        None => {
            return Err("Failed to obtain read lock".to_string());
        }
    };

    comm_channel
        .send_text(&serialized)
        .await
        .map_err(|_| "New transfer failed to notify")?;

    app.emit("newTransfer", new_transfer.clone())
        .map_err(|_| "New Transfer failed to notify")?;

    let label_name = format!(
        "Transfer{}",
        serde_json::to_string(&TransferDataChannelInfo {
            file_name: new_transfer.file_name,
            file_size: new_transfer.file_size as u64,
            transfer_id: new_transfer.transfer_id.clone()
        })
        .map_err(|_| "Failed to serialize transfer data channel info")?
    );

    let transfer_data_channel = match read_lock
        .peer_conn
        .create_data_channel(&label_name, None)
        .await
    {
        Ok(ch) => {
            if let Err(e) = PeerConnHandler::wait_for_channel(&ch).await {
                let channel = comm_channel.clone();
                let app_handle = app.clone();

                tokio::spawn(async move {
                    PeerConnHandler::emit_state_update(
                        new_transfer.transfer_id,
                        TransferState::Error,
                        false,
                        app_handle,
                        channel,
                    )
                    .await
                });

                return Err(e);
            };
            ch
        }
        Err(_) => {
            let channel = comm_channel.clone();
            let app_handle = app.clone();

            tokio::spawn(async move {
                PeerConnHandler::emit_state_update(
                    new_transfer.transfer_id,
                    TransferState::Error,
                    false,
                    app_handle,
                    channel,
                )
                .await
            });

            return Err("Failed to create transfer channel".to_string());
        }
    };
    drop(rdr);

    let mut buf = vec![0u8; 64 * 1024];
    let mut file = match File::open(file_info.file_path).await {
        Ok(f) => f,
        Err(_) => {
            let _ = transfer_data_channel.close().await;

            tokio::spawn(async move {
                PeerConnHandler::emit_state_update(
                    new_transfer.transfer_id,
                    TransferState::Error,
                    false,
                    app.clone(),
                    comm_channel.clone(),
                )
                .await
            });

            return Err("Failed to open file".to_string());
        }
    };
    let mut curr = 0u64;
    let mut timer = Instant::now();

    let mut file_upload = async || {
        loop {
            run_pause_loop(&app, &new_transfer.transfer_id).await;
            let byte_count = match file.read(&mut buf).await {
                Ok(cnt) => cnt,
                Err(_) => {
                    let _ = transfer_data_channel.close().await;
                    return Err::<(), String>("Failed to read file".to_string());
                }
            };

            if byte_count == 0 {
                break;
            }

            if let Err(_) = transfer_data_channel
                .send(BytesMut::from(&buf[..byte_count]))
                .await
            {
                let _ = transfer_data_channel.close().await;
                return Err("Failed to send buffer".to_string());
            };

            curr += byte_count as u64;
            if timer.elapsed() > Duration::from_millis(700) {
                let _ = app.emit(
                    "progress",
                    Progress {
                        curr,
                        id: new_transfer.transfer_id.clone(),
                        total: file_info.file_size as u64,
                    },
                );
                timer = Instant::now();
            }
        }
        Ok(())
    };

    let cancelled_state = app.state::<RwLock<CancelledTransfers>>();
    let mut errored = false;

    match tokio::select! {
        res1 = file_upload()=> {res1},
        _ = (async || {
            while let None = cancelled_state.read().await.0.get(&new_transfer.transfer_id) {
                time::sleep(Duration::from_millis(200)).await;
            }
        })()=> {Ok(())}
    } {
        Ok(_) => {}
        Err(_) => errored = true,
    };

    let _ = transfer_data_channel.close().await;

    let incomplete_upload = curr < file_info.file_size;

    let state = (|| {
        if errored {
            TransferState::Error
        } else if incomplete_upload {
            TransferState::Cancelled
        } else {
            TransferState::Finished
        }
    })();

    let _ = app.emit(
        "transferUpdate",
        TransferUpdate {
            state,
            transfer_id: new_transfer.transfer_id,
        },
    );

    Ok(())
}
