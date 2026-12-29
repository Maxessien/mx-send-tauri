import { FileRes, FileResType, NewTransfer } from "./tauri-rust"

export interface List {
  direction: "asc" | "desc",
  sortBy: "name" | "size" | "createdAt"
  search: string,
  list: FileRes[]
}

export type AllFiles = Record<FileResType, FileRes[]> & {selected: FileRes[], transfers: NewTransfer[]}