import { useSelector } from "react-redux";
import { RootState } from "../../store";
import { TabListItemProps } from "../../types";
import { FILE_PREVIEW_IMAGES, formatFileSize } from "../../utils/file-utils";
import { FaCheck } from "react-icons/fa";
import { openPath } from "@tauri-apps/plugin-opener";
import { platform } from "@tauri-apps/plugin-os"
import { view } from "tauri-plugin-view-api"
import { useSelectFile } from "../../hooks/useFiles";

const TabListItem = ({
  fileName,
  filePath,
  fileSize,
  previewImgUrl,
  type,
  mod,
}: TabListItemProps) => {
  const selected = useSelector((state: RootState) => state.files.selected);
  const { handleSelection } = useSelectFile();

  const checkSelected = () =>
    selected.find(
      ({ file_name, file_path }) =>
        fileName === file_name && filePath === file_path,
    );

  return (
    <>
      <div
        onClick={() =>
          handleSelection({
            file_name: fileName,
            file_path: filePath,
            file_size: fileSize,
            file_type: type,
            last_modified: mod,
          })
        }
        className="flex relative cursor-pointer w-full gap-2 sm:gap-4 justify-between items-center bg-(--main-tertiary) hover:bg-(--main-tertiary-light) transition-all duration-200 shadow-[inset_0px_0px_10px_-8px_var(--text-secondary)] px-3 py-2 rounded-md"
      >
        <div onClick={(e) => {
          e.stopPropagation()
          platform() === "android" ? view(filePath) : openPath(filePath)
        }} className="sm:w-15 sm:min-w-15 w-8 aspect-square rounded-md overflow-hidden">
          <img
            className="object-cover object-center w-full h-full"
            src={previewImgUrl || FILE_PREVIEW_IMAGES?.[type]}
            alt="Image"
          />
        </div>
        <div className="space-y-2 max-w-[calc(100%-58px)] sm:max-w-[calc(100%-85px)]  flex-1">
          <p className="sm:text-base text-sm line-clamp-2 wrap-break-word font-medium text-left">
            {fileName}
          </p>
          <p className="text-sm line-clamp-2 wrap-break-word font-medium text-left">
            {formatFileSize(fileSize)}
          </p>
        </div>
        <button
          {...(checkSelected()
            ? { style: { background: " var(--main-primary)", border: "none" } }
            : {})}
          className="w-4 min-w-4 aspect-square rounded-[3px] border border-(--text-secondary)"
        >
          {checkSelected() && (
            <span className="w-full flex justify-center items-center text-[11px] font-medium h-full rounded-[2.5px]">
              <FaCheck />
            </span>
          )}
        </button>
      </div>
    </>
  );
};

export default TabListItem;
