use std::{path::PathBuf, time::SystemTime};

use serde::{Deserialize, Serialize};
use uuid::Uuid;

pub struct SessionId(pub Uuid);

#[derive(Serialize)]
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

#[derive(Serialize, Deserialize)]
pub struct TransferUpdate {
    pub state: TransferState,
    pub transfer_id: String
}

#[derive(Serialize, Deserialize)]
pub enum CommMessage {
    CancelEvent(String),
    PauseEvent(String),
    TransferStateUpdate(TransferUpdate),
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

#[derive(Serialize, Clone)]
pub struct NewTransfer {
    pub transfer_id: String,
    pub file_name: String,
    pub file_size: u64,
    pub state: TransferState,
    pub is_incoming: bool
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
    pub offer: String,
}

#[derive(Serialize, Deserialize)]
pub struct MakeOfferRes {
    pub answer: String,
}

#[derive(Serialize, Deserialize)]
pub enum ConnectionRole {
    Sender,
    Reciever,
    Nil
}

#[derive(Serialize, Deserialize)]
pub struct ConnectionState {
    pub role: ConnectionRole,
    pub is_connected: bool,
}
