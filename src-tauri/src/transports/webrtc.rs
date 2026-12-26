use async_trait::async_trait;
use std::sync::Arc;
use tokio::sync::RwLock;
use webrtc::{
    data_channel::{DataChannel, DataChannelEvent::OnMessage},
    error::Error,
    peer_connection::{
        PeerConnection, PeerConnectionBuilder, PeerConnectionEventHandler, RTCConfigurationBuilder,
        RTCPeerConnectionState,
    },
};

use crate::utils::models::{
    CommMessage::{self, CancelEvent, PauseEvent, TransferStateUpdate},
    ConnectionRole::Nil,
    ConnectionState,
};

pub struct PeerConnHandler {
    pub conn_state: RwLock<ConnectionState>,
    pub comm_data_channel: Option<Arc<dyn DataChannel>>,
}

#[async_trait]
impl PeerConnectionEventHandler for PeerConnHandler {
    async fn on_connection_state_change(&self, state: RTCPeerConnectionState) {
        let mut write_lock = self.conn_state.write().await;
        match state {
            RTCPeerConnectionState::Connected => {
                write_lock.is_connected = true;
            }
            RTCPeerConnectionState::Closed => write_lock.is_connected = false,
            RTCPeerConnectionState::Failed => {
                // Implement ICE restart
            }
            _ => {}
        };
    }
    async fn on_data_channel(&self, data_channel: Arc<dyn DataChannel>) {
        let label = data_channel.label().await.unwrap_or("Unkwown".to_string());
        if label == "Transfer" {
        } else if label == "Communication" {
            while let Some(data) = data_channel.poll().await {
                if let OnMessage(msg) = data
                    && let Ok(parsed) = serde_json::from_slice::<CommMessage>(&msg.data)
                {
                    match parsed {
                        CancelEvent(id) => {}
                        PauseEvent(id) => {}
                        TransferStateUpdate(update) => {}
                    }
                };
            }
        }
    }
}

pub struct WebRTCInterface {
    pub handler: Arc<PeerConnHandler>,
    pub peer_conn: Box<dyn PeerConnection>,
}

impl WebRTCInterface {
    pub async fn new() -> Result<Self, Error> {
        let handler = Arc::new(PeerConnHandler {
            conn_state: RwLock::new(ConnectionState {
                role: Nil,
                is_connected: false,
            }),
            comm_data_channel: None,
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

    pub async fn reset(&mut self) {
        // Reset Communication Data Channel
        self.handler = Arc::new(PeerConnHandler {
            conn_state: RwLock::new(ConnectionState {
                role: Nil,
                is_connected: false,
            }),
            comm_data_channel: None,
        });
    }
}
