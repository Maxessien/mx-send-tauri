import { createSlice } from "@reduxjs/toolkit";
import { ActiveTab, ActiveTabState } from "../types";


const initialState: ActiveTabState = { activeTab: "Audio" };

const activeTab = createSlice({
    name: "activeTab",
    initialState,
    reducers: {
        changeTab: (state, { payload }: { payload: ActiveTab }) => {
            state.activeTab = payload;
        },
    },
});

const activeTabReducer = activeTab.reducer;

export default activeTabReducer;

export const { changeTab } = activeTab.actions;
