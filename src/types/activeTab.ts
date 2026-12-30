import { FileResType } from "./tauri-rust";

export type ActiveTab = FileResType | "transfers"

export interface ActiveTabState {
    activeTab: ActiveTab;
}
