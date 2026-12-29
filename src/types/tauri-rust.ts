export type FileResType = "Audio" | "Video" | "Document" | "Image" | "Other";

export interface SystemTime {
  secs_since_epoch: number;
  nanos_since_epoch: number;
}

export interface FileRes {
  file_name: string;
  file_path: string;
  file_size: number;
  file_type: FileResType;
  last_modified: SystemTime;
}

export interface FolderRes {
  folder_name: string,
  path: string
}

export interface DirList {
  folders: FolderRes[],
  files: FileRes[]
}

export type TranferState =
  "Active" | "Pending" | "Finished" | "Cancelled" | "Error" | "Paused";

export interface TransferUpdate {
  transfer_id: string,
  state: TranferState
}

export interface NewTransfer {
  transfer_id: string,
  state: TranferState,
  file_name: string,
  file_size: number,
  is_incoming: boolean
}

export interface Progress {
  curr: number,
  total: number,
  id: string
}

export type ConnectionRole = "Sender" | "Reciever" | "Nil"

export interface ConnectionState {
  role: ConnectionRole,
  is_connected: boolean
}
