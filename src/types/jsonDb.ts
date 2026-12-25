export type AppTheme = "dark" | "light" | "system"

export interface AppSettings {
    theme: AppTheme,
    cacheTraversalResult: boolean,
    organizeFilesByType: boolean,
    saveTransferHistory: boolean,
    keepScreenAwake: boolean,
    extraTraversalPaths: string[],
    firstTimeUse: boolean,
    showUpdatePopup: {version: string, show: boolean, timeChecked: number}
}