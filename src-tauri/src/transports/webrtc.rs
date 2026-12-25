use async_trait::async_trait;
use std::sync::Arc;
use tokio::sync::RwLock;
use webrtc::{
    data_channel::DataChannel, error::Error, peer_connection::{
        PeerConnection, PeerConnectionBuilder, PeerConnectionEventHandler, RTCConfigurationBuilder, RTCPeerConnectionState,
    },
};

use crate::utils::models::{ConnectionRole::Nil, ConnectionState};

pub struct PeerConnHandler {
    pub conn_state: Arc<RwLock<ConnectionState>>,
    pub comm_data_channel: Arc<RwLock<Option<Arc<dyn DataChannel>>>>,
    pub transfer_data_channels: Arc<RwLock<Vec<Arc<dyn DataChannel>>>>,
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
        if label == "Transfer"
            && let mut write_lock = self.transfer_data_channels.write().await
        {
            write_lock.push(data_channel);
        } else if label == "Communication"
            && let mut write_lock = self.comm_data_channel.write().await
        {
            // Close existing comm channel and overwrite handle with new one
            if let Some(has_comm_channel) = write_lock.take() {
                let _ = has_comm_channel.close().await;
            }
            *write_lock = Some(data_channel)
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
            conn_state: Arc::new(RwLock::new(ConnectionState {
                role: Nil,
                is_connected: false,
            })),
            comm_data_channel: Arc::new(RwLock::new(None)),
            transfer_data_channels: Arc::new(RwLock::new(vec![])),
        });
        
        let config = RTCConfigurationBuilder::new()
            .with_ice_servers(vec![])
            .build();
        
        let pc = PeerConnectionBuilder::new()
            .with_configuration(config)
            .with_handler(handler.clone())
            .with_udp_addrs(vec!["0.0.0.0:0"])
            .with_tcp_addrs(vec!["0.0.0.0:0"])
            .build().await?;

        Ok(WebRTCInterface {
            handler,
            peer_conn: Box::new(pc),
        })
    }
}
