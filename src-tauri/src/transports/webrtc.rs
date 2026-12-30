use async_trait::async_trait;
use std::{sync::Arc, time::Duration};
use tauri::{AppHandle, Emitter, Manager};
use tokio::{
    fs::{File, remove_file},
    io::AsyncWriteExt,
    sync::{Mutex, RwLock},
    time::{self, Instant},
};
use tokio_util::sync::CancellationToken;
use webrtc::{
    data_channel::{
        DataChannel,
        DataChannelEvent::{self, OnMessage},
    },
    error::Error,
    peer_connection::{
        PeerConnection, PeerConnectionBuilder, PeerConnectionEventHandler, RTCConfigurationBuilder,
        RTCIceGatheringState, RTCPeerConnectionState,
    },
};

use crate::utils::{
    commands::{cancel_transfer, pause_transfer},
    file::{get_file_type, get_save_dir, handle_duplicate_path, sanitize_filename},
    helpers::run_pause_loop,
    models::{
        CancelledTransfers,
        CommMessage::{self, CancelEvent, NewTransferMsg, PauseEvent, TransferStateUpdate},
        ConnectionRole::{self, Nil},
        ConnectionState, NewTransfer, Progress, TransferDataChannelInfo, TransferState,
        TransferUpdate,
    },
};

pub struct PeerConnHandler {
    pub conn_state: RwLock<ConnectionState>,
    pub app_handle: AppHandle,
    pub comm_data_channel: RwLock<Option<Arc<dyn DataChannel>>>,
    pub cncln_token: CancellationToken,
}

impl PeerConnHandler {
    pub async fn emit_state_update(
        transfer_id: String,
        new_state: TransferState,
        is_external: bool,
        app_handle: AppHandle,
        channel: Arc<dyn DataChannel>,
    ) {
        let _ = app_handle.emit(
            "transferUpdate",
            TransferUpdate {
                state: if new_state == TransferState::Resume {
                    TransferState::Active
                } else {
                    new_state.clone()
                },
                transfer_id: transfer_id.clone(),
            },
        );

        if !is_external
            && let Ok(parsed) =
                serde_json::to_string(&CommMessage::TransferStateUpdate(TransferUpdate {
                    state: new_state.clone(),
                    transfer_id: transfer_id.clone(),
                }))
        {
            if (new_state == TransferState::Cancelled
                || new_state == TransferState::Resume
                || new_state == TransferState::Paused)
                && let Ok(event) = serde_json::to_string(
                    &(if new_state == TransferState::Cancelled {
                        CommMessage::CancelEvent(transfer_id)
                    } else {
                        CommMessage::PauseEvent(transfer_id)
                    }),
                )
            {
                let _ = channel.send_text(&event).await;
            }
            let _ = channel.send_text(&parsed).await;
        };
    }

    pub async fn wait_for_channel(comm_channel: &Arc<dyn DataChannel>) -> Result<(), String> {
        let wait = async || {
            let mut opened = false;
            while let Some(ev) = comm_channel.poll().await {
                match ev {
                    DataChannelEvent::OnOpen => {
                        opened = true;
                        break;
                    }
                    _ => {
                        return Err("Failed to open channel".to_string());
                    }
                }
            }

            if opened {
                Ok(())
            } else {
                let _ = comm_channel.close().await;
                Err("Channel stopped streaming early".to_string())
            }
        };

        tokio::select! {
            val = wait() => {
                return val
            },
            _ = tokio::time::sleep(Duration::from_millis(10_000))=> {
                let _ = comm_channel.close().await;
                return Err("Wait timed out".to_string());
            }
        };
    }

    pub async fn poll_comm_channel(&self, data_channel: Arc<dyn DataChannel>) {
        let app_handle = self.app_handle.clone();

        tokio::task::spawn(async move {
            while let Some(data) = data_channel.poll().await {
                if let OnMessage(msg) = data
                    && let Ok(parsed) = serde_json::from_slice::<CommMessage>(&msg.data)
                {
                    match parsed {
                        CancelEvent(id) => {
                            cancel_transfer(app_handle.clone(), id, true).await;
                        }
                        // Pause logic not yet implemented
                        PauseEvent(id) => pause_transfer(app_handle.clone(), id, true).await,
                        TransferStateUpdate(update) => {
                            let _ = app_handle.emit("transferUpdate", update);
                        }
                        NewTransferMsg(transfer) => {
                            let _ = app_handle.emit(
                                "newTransfer",
                                NewTransfer {
                                    is_incoming: true,
                                    ..transfer
                                },
                            );
                        }
                    }
                };
            }
        });
    }
}

#[async_trait]
impl PeerConnectionEventHandler for PeerConnHandler {
    async fn on_ice_gathering_state_change(&self, state: RTCIceGatheringState) {
        if state == RTCIceGatheringState::Complete {
            self.cncln_token.cancel();
        }
    }

    async fn on_connection_state_change(&self, state: RTCPeerConnectionState) {
        let mut write_lock = self.conn_state.write().await;
        match state {
            RTCPeerConnectionState::Connected => {
                write_lock.is_connected = true;
            }
            RTCPeerConnectionState::Closed => write_lock.is_connected = false,
            RTCPeerConnectionState::Failed => {
                write_lock.is_connected = false
                // Implement ICE restart
            }
            _ => {}
        };
    }
    async fn on_data_channel(&self, data_channel: Arc<dyn DataChannel>) {
        let label = data_channel.label().await.unwrap_or("Unkwown".to_string());
        let app_handle_clone = self.app_handle.clone();
        let data_channel_clone = data_channel.clone();
        let comm_data_channel_clone = match self.comm_data_channel.read().await.as_ref() {
            Some(ch) => Some(ch.clone()),
            None => None,
        };

        if label.starts_with("Transfer") {
            tokio::spawn(async move {
                let cancelled_state = app_handle_clone.state::<RwLock<CancelledTransfers>>();
                if let Some(transfer_info) = label.strip_prefix("Transfer")
                    && let Ok(parsed) =
                        serde_json::from_str::<TransferDataChannelInfo>(transfer_info)
                    && cancelled_state
                        .read()
                        .await
                        .0
                        .get(&parsed.transfer_id)
                        .is_none()
                    && let sanitized_name = sanitize_filename(&parsed.file_name)
                    && let Ok(dir) =
                        get_save_dir(&app_handle_clone, Some(get_file_type(&sanitized_name))).await
                    && let file_path_tmp = dir.join(&sanitized_name)
                    && let file_path =
                        handle_duplicate_path(&file_path_tmp).unwrap_or(file_path_tmp.clone())
                    && let Ok(mut file) = File::create(&file_path).await
                {
                    let mut recieved: u64 = 0;
                    let mut timer = Instant::now();

                    let mut file_download = async || {
                        while let Some(data) = data_channel_clone.poll().await {
                            run_pause_loop(&app_handle_clone, &parsed.transfer_id).await;

                            if let OnMessage(bytes) = data
                                && let Ok(_) = file.write_all(&bytes.data).await
                            {
                                recieved += bytes.data.len() as u64;
                                if timer.elapsed() > Duration::from_millis(700) {
                                    let _ = app_handle_clone.emit(
                                        "progress",
                                        Progress {
                                            curr: recieved,
                                            id: parsed.transfer_id.clone(),
                                            total: parsed.file_size,
                                        },
                                    );
                                    timer = Instant::now();
                                }
                            };
                        }
                    };

                    let incomplete_state = Arc::new(Mutex::new(TransferState::Error));
                    let inc_state_clone = incomplete_state.clone();

                    tokio::select! {
                        _ = (async || {
                                while let None = cancelled_state.read().await.0.get(&parsed.transfer_id) {
                                    time::sleep(Duration::from_millis(200)).await;
                                }
                                let mut lock = inc_state_clone.lock().await;
                                *lock = TransferState::Cancelled;
                            })() => {},
                        _ = file_download() => {}
                    };

                    // Delete partial file writes
                    if recieved < parsed.file_size {
                        drop(file);
                        let _ = remove_file(file_path).await;
                        let state = incomplete_state.lock().await.clone();
                        if let Some(channel) = comm_data_channel_clone {
                            PeerConnHandler::emit_state_update(
                                parsed.transfer_id,
                                state,
                                false,
                                app_handle_clone,
                                channel,
                            )
                            .await;
                        };
                        return ();
                    }

                    if let Err(_) = file.flush().await {
                        if let Some(channel) = comm_data_channel_clone {
                            PeerConnHandler::emit_state_update(
                                parsed.transfer_id.clone(),
                                TransferState::Error,
                                false,
                                app_handle_clone.clone(),
                                channel,
                            )
                            .await;
                        };

                        return ();
                    };

                    let _ = app_handle_clone.emit(
                        "transferUpdate",
                        TransferUpdate {
                            state: TransferState::Finished,
                            transfer_id: parsed.transfer_id,
                        },
                    );
                } else {
                    // Close data channel if necessary parameters cannot be processed
                    let _ = data_channel_clone.close().await;
                }
            });
        } else if label == "Communication" {
            let mut write_lock = self.comm_data_channel.write().await;
            *write_lock = Some(data_channel.clone());

            drop(write_lock);

            self.poll_comm_channel(data_channel).await;
        }
    }
}

pub struct WebRTCInterface {
    pub handler: Arc<PeerConnHandler>,
    pub peer_conn: Box<dyn PeerConnection>,
}

impl WebRTCInterface {
    pub async fn new(app_handle: AppHandle, role: Option<ConnectionRole>) -> Result<Self, Error> {
        let handler = Arc::new(PeerConnHandler {
            conn_state: RwLock::new(ConnectionState {
                role: role.unwrap_or(Nil),
                is_connected: false,
            }),
            comm_data_channel: RwLock::new(None),
            app_handle,
            cncln_token: CancellationToken::new(),
        });

        let config = RTCConfigurationBuilder::new()
            .with_ice_servers(vec![])
            .build();

        let pc = PeerConnectionBuilder::new()
            .with_configuration(config)
            .with_handler(handler.clone())
            .with_udp_addrs(vec!["0.0.0.0:0"])
            .with_tcp_addrs(vec!["0.0.0.0:0"])
            .build()
            .await?;

        Ok(WebRTCInterface {
            handler,
            peer_conn: Box::new(pc),
        })
    }

    pub async fn reset(&mut self, app_handle: AppHandle) {
        if let Some(comm_ch) = self.handler.comm_data_channel.read().await.as_ref() {
            let _ = comm_ch.close().await;
        }

        let _ = self.peer_conn.close().await;

        // Reset Communication Data Channel
        self.handler = Arc::new(PeerConnHandler {
            conn_state: RwLock::new(ConnectionState {
                role: Nil,
                is_connected: false,
            }),
            comm_data_channel: RwLock::new(None),
            app_handle,
            cncln_token: CancellationToken::new(),
        });
    }
}
