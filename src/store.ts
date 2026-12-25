import { configureStore } from "@reduxjs/toolkit";
import activeTabReducer from "./store-slices/activeTabs";
import windowSizeReducer from "./store-slices/windowSizeSlice";
import settingsReducer from "./store-slices/settingsSlice";


const store = configureStore({
    reducer: {
        activeTab: activeTabReducer,
        windowSize: windowSizeReducer,
        settings: settingsReducer,
    }
})

export type RootState = ReturnType<typeof store.getState>

export default store;