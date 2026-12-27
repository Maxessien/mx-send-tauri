use std::{collections::{HashMap}, path::PathBuf, time::SystemTime};

use serde::{Deserialize, Serialize};
use uuid::Uuid;
use webrtc::peer_connection::RTCSessionDescription;

pub struct SessionId(pub Uuid);

#[derive(Deserialize, Serialize, Clone)]
pub enum FileType {
    Audio,
    Video,
    Document,
    Image,
}

#[derive(Deserialize)]
pub struct WsSessionQuery {
    pub session: String,
}

#[derive(Serialize, Deserialize)]
pub struct CreateConnRes {
    pub session_id: Uuid,
    pub ip_address: String,
    pub port: String,
}

#[derive(Serialize, Deserialize)]
pub struct FileRes {
    pub file_name: String,
    pub file_size: u64,
    pub file_path: PathBuf,
    pub last_modified: SystemTime,
    pub file_type: String,
}

#[derive(Clone)]
pub struct FileInfo {
    pub name: String,
    pub size: u64,
    pub id: Uuid,
    pub path: PathBuf,
    pub file_type: FileType,
}

pub struct AllowedFileList {
    pub list: Vec<FileInfo>,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct TransferUpdate {
    pub state: TransferState,
    pub transfer_id: String
}

#[derive(Serialize, Deserialize)]
pub enum CommMessage {
    CancelEvent(String),
    PauseEvent(String),
    TransferStateUpdate(TransferUpdate),
    NewTransferMsg(NewTransfer),
}

#[derive(Deserialize, Clone, Serialize)]
pub enum TransferState {
    Active,
    Pending,
    Finished,
    Error,
    Paused,
    Cancelled
}

#[derive(Serialize, Deserialize, Clone)]
pub struct NewTransfer {
    pub transfer_id: String,
    pub file_name: String,
    pub file_size: u64,
    pub state: TransferState,
    pub is_incoming: bool
}

#[derive(Serialize, Deserialize, Clone)]
pub struct TransferDataChannelInfo {
    pub transfer_id: String,
    pub file_name: String,
    pub file_size: usize,
}

#[derive(Serialize, Clone)]
pub struct Progress {
    pub id: String,
    pub curr: usize,
    pub total: usize,
}

#[derive(Deserialize)]
pub struct FileInfoQuery {
    pub name: String,
    pub size: usize,
    pub transfer_id: String,
    pub sender_id: String,
}

#[derive(Serialize)]
pub struct FolderRes {
    pub folder_name: String,
    pub path: PathBuf,
}

#[derive(Serialize)]
pub struct DirList {
    pub folders: Vec<FolderRes>,
    pub files: Vec<FileRes>,
}

pub struct CancelOngoingUpload {
    pub val: bool,
}

pub struct CancelOngoingDownload {
    pub val: bool,
}

#[derive(Serialize, Deserialize)]
pub struct MakeOfferReq {
    pub offer: RTCSessionDescription,
}

#[derive(Serialize, Deserialize)]
pub struct MakeOfferRes {
    pub answer: RTCSessionDescription,
}

#[derive(Serialize, Deserialize, Clone)]
pub enum ConnectionRole {
    Sender,
    Reciever,
    Nil
}

#[derive(Serialize, Deserialize, Clone)]
pub struct ConnectionState {
    pub role: ConnectionRole,
    pub is_connected: bool,
}

#[derive(Serialize, Deserialize)]
pub struct PausedTransfers(pub HashMap<String, bool>);

#[derive(Serialize, Deserialize)]
pub struct CancelledTransfers(pub HashMap<String, bool>);

impl PausedTransfers {
    pub fn new()-> Self {
        PausedTransfers(HashMap::new())
    }
}

impl CancelledTransfers {
    pub fn new()-> Self {
        CancelledTransfers(HashMap::new())
    }
}
