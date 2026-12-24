import { useEffect } from "react";
import { useDispatch, useSelector } from "react-redux";
import { io, Socket } from "socket.io-client";
import { RootState } from "../store";
import { updateTransferProgress } from "../store-slices/allFilesSlice";
import { setConnection } from "../store-slices/connectionSlice";
import { Transfer } from "../types";
import { invoke } from "@tauri-apps/api/core";
import { emitCancelEvent } from "../utils/file-utils";


export let socket: Socket | null = null

const useWebsocket = () => {
  const { connectionInfo, isConnected, role, count } = useSelector(
    (state: RootState) => state.connection,
  );
  const appSessionId = useSelector((state: RootState)=> state.appSession)
  const dispatch = useDispatch();
  useEffect(() => {
    if (socket) {
      socket.close();
      dispatch(setConnection({ connectionInfo, count, isConnected, role }))
      socket = null
    }
    if (isConnected || role === "sender") {
      const url = `http://${connectionInfo.ip_address}:${connectionInfo.port}`;
      socket = io(url, {
        path: "/ws",
        query: { session: connectionInfo.session_id },
      });

      dispatch(setConnection({connectionInfo, count, isConnected, role}))

      socket.on("connect", () => {
        console.log("Socket connected")
      });
      socket.on("disconnect", (reason, desc) =>{
        console.log("Socket disconnected", { reason, desc })
        dispatch(
          setConnection({
            count: 0,
            isConnected: false,
            role: "receiver",
            connectionInfo: { ip_address: "", port: "", session_id: "" },
          }),
        );
        socket = null
      });
      socket.on("newConnection", () => {
        console.log("new connection")
        dispatch(
          setConnection({
            connectionInfo,
            count: count + 1,
            isConnected: true,
            role,
          }),
        );
      });
      socket.on("progress", async (data: Transfer) => {
        let cancelled = false

        if (data.is_transferring && data.is_cancelled && data.sender_id === appSessionId && role !== "sender") {
          await invoke("cancel_upload");
          emitCancelEvent(data, socket);
          cancelled = true
        } else if (data.is_transferring && data.is_cancelled && data.sender_id !== appSessionId && role !== "sender") {
          await invoke("cancel_download");
          emitCancelEvent(data, socket);
          cancelled = true
        }

        dispatch(updateTransferProgress({...data, current: cancelled ? 0 : data.current}));
      });
    }
  }, [isConnected, role]);

  return { socket };
};

export default useWebsocket;
