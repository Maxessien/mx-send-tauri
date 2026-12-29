import { createSlice, PayloadAction } from "@reduxjs/toolkit";
import { AllFiles, FileRes, NewTransfer } from "../types";

const filesSliceInit: AllFiles = {
  Audio: [],
  Document: [],
  Image: [],
  Other: [],
  Video: [],
  selected: [],
  transfers: [],
};

const filesSlice = createSlice({
  name: "files",
  initialState: filesSliceInit,
  reducers: {
    update: (
      state,
      {
        payload: { data, field },
      }: PayloadAction<{
        field: Exclude<keyof AllFiles, "transfers">;
        data: ((prev: FileRes[]) => FileRes[]) | FileRes[];
      }>,
    ) => {
      const prev = state[field];

      state[field] = Array.isArray(data) ? data : data(prev);
    },

    updateTransfers: (
      state,
      {
        payload,
      }: PayloadAction<
        ((prev: NewTransfer[]) => NewTransfer[]) | NewTransfer[]
      >,
    ) => {
      const prev = state.transfers;

      state.transfers = Array.isArray(payload) ? payload : payload(prev);
    },
  },
});

const fileSliceReducer = filesSlice.reducer;

export const { update, updateTransfers } = filesSlice.actions;

export default fileSliceReducer;
