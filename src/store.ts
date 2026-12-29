import { configureStore } from "@reduxjs/toolkit";
import activeTabReducer from "./store-slices/activeTabs";
import windowSizeReducer from "./store-slices/windowSizeSlice";
import settingsReducer from "./store-slices/settingsSlice";
import fileSliceReducer from "./store-slices/filesSlice";

const store = configureStore({
  reducer: {
    activeTab: activeTabReducer,
    windowSize: windowSizeReducer,
    settings: settingsReducer,
    files: fileSliceReducer,
  },
});

export type RootState = ReturnType<typeof store.getState>;
export type RootDispatch = typeof store.dispatch;

export default store;
