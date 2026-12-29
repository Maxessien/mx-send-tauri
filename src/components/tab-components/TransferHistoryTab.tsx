// import { useEffect, useState } from "react";
// import { useSelector } from "react-redux";
// import { RootState } from "../../store";
// import { FileTransferred, MergedHistory } from "../../types";
// import {
//   FILE_PREVIEW_IMAGES,
//   formatFileSize,
//   sortTransferred,
// } from "../../utils/file-utils";
// import Button from "../reusable-components/Button";
// import { openPath } from "@tauri-apps/plugin-opener";
// import { toast } from "react-toastify";
// import { invoke } from "@tauri-apps/api/core";
// import { platform } from "@tauri-apps/plugin-os";
// import { view } from "tauri-plugin-view-api";

// const TransferHistoryTab = () => {
//   const { transferred } = useSelector((state: RootState) => state.files);
//   const [historyActiveTab, setHistoryActiveTab] = useState<"sent" | "received">(
//     "received",
//   );
//   const [sorted, setSorted] = useState<{ received: MergedHistory[], sent: MergedHistory[] }>(sortTransferred(transferred));

//   useEffect(() => {
//     (() => {
//       setSorted(sortTransferred(transferred));
//     })();
//   }, [transferred]);

//   const openFile = async ({file_name, file_path, type, isReceived}: FileTransferred) => {
//     try {
//       const path = !isReceived ? file_path : await invoke<string>("get_transfer_path", {
//         fileName: file_name,
//         fileType: type.slice(0, 1).toUpperCase() + type.slice(1),
//       });
//       await (platform() === "android" ? view(path) : openPath(path));
//     } catch (err) {
//       console.log(err);
//       toast.error("Unable to open file");
//     }
//   };

//   return (
//     <section className="w-full space-y-3">
//       <h2 className="w-full text-left font-semibold text-2xl">History</h2>
//       <div className="w-full flex gap-1">
//         <button
//           onClick={() => setHistoryActiveTab("received")}
//           className={`flex-1 inline-flex justify-center items-center hover:bg-(--main-tertiary) text-xl font-medium px-3 py-2 ${historyActiveTab === "received" ? "border-b-2 border-b-(--main-primary)" : ""}`}
//         >
//           Received
//         </button>
//         <button
//           onClick={() => setHistoryActiveTab("sent")}
//           className={`flex-1 inline-flex justify-center items-center hover:bg-(--main-tertiary) text-xl font-medium px-3 py-2 ${historyActiveTab === "sent" ? "border-b-2 border-b-(--main-primary)" : ""}`}
//         >
//           Sent
//         </button>
//       </div>

//       <div className="space-y-2.6">
//         {sorted[historyActiveTab].length > 0 ? sorted[historyActiveTab].map(({ date, files }) => {
//           return <div key={date} className="space-y-2">
//               <h3 className="w-full text-center font-medium text-xl">{date}</h3>
//               <div className="space-y-1.5">
//                 {files
//                   .filter(({ isReceived }) =>
//                     historyActiveTab === "received" ? isReceived : !isReceived,
//                   )
//                   .map((f) => {
//                     const { file_name, file_size, type } = f;
//                     return (
//                       <div className="flex relative w-full gap-2 sm:gap-4 justify-between items-center bg-(--main-tertiary) hover:bg-(--main-tertiary-light) transition-all duration-200 shadow-[inset_0px_0px_10px_-8px_var(--text-secondary)] px-3 py-2 rounded-md">
//                         <div className="sm:w-15 sm:min-w-15 w-8 aspect-square rounded-md overflow-hidden">
//                           <img
//                             className="object-cover object-center w-full h-full"
//                             src={FILE_PREVIEW_IMAGES?.[type]}
//                             alt="Image"
//                           />
//                         </div>
//                         <div className="space-y-2 max-w-[calc(100%-120px)] sm:max-w-[calc(100%-200px)]  flex-1">
//                           <p className="sm:text-base text-sm w-full line-clamp-2 wrap-break-word font-medium text-left">
//                             {file_name}
//                           </p>
//                           <p className="text-sm line-clamp-2 wrap-break-word font-medium text-left">
//                             {formatFileSize(file_size)}
//                           </p>
//                         </div>
//                         <Button
//                           size="small"
//                           rounded="rounded-md"
//                           attrs={{ onClick: () => openFile(f) }}
//                         >
//                           Open
//                         </Button>
//                       </div>
//                     );
//                   })}
//               </div>
//             </div>;
//         }) : <p className="w-full text-2xl font-semibold text-center py-3 px-2">No files { historyActiveTab === "received" ? "Received" : "Sent" }</p>}
//       </div>
//     </section>
//   );
// };

// export default TransferHistoryTab;
