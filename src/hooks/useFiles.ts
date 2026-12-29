import { useQuery } from "@tanstack/react-query";
import { DirList, FileRes, FileResType } from "../types";
import { useAppDispatch, useAppSelector } from "./useSlice";
import { invoke } from "@tauri-apps/api/core";
import { update } from "../store-slices/filesSlice";
import { determineFilesEqual } from "../utils/file-utils";
import { useEffect, useState } from "react";

const useGetFiles = (fileType: FileResType) => {
  const { extraTraversalPaths } = useAppSelector((st) => st.settings);

  const query = useQuery({
    queryKey: ["getFiles", fileType, ...extraTraversalPaths],
    queryFn: async () => {
      const files = await invoke<FileRes[]>("list_files", {
        fileType,
        extraPaths: extraTraversalPaths,
      });

      return files;
    },
    refetchOnReconnect: true,
    staleTime: Infinity,
    refetchOnWindowFocus: false,
    retry: 3,
  });

  return { query };
};

const useSelectFile = () => {
  const selected = useAppSelector((st) => st.files.selected);
  const dispatch = useAppDispatch();

  const handleSelection = (fileRes: FileRes) => {
    const isSelected = selected.find(
      ({ file_name, file_path }) =>
        fileRes.file_name === file_name && fileRes.file_path === file_path,
    );

    isSelected
      ? dispatch(
          update({
            field: "selected",
            data: (prev) =>
              prev.filter((val) => !determineFilesEqual(val, fileRes)),
          }),
        )
      : dispatch(
          update({ field: "selected", data: (prev) => [...prev, fileRes] }),
        );
  };

  return { handleSelection };
};

const useGetDirList = (startDir: string | null = null) => {
  const [dirList, setDirList] = useState<DirList>({ files: [], folders: [] });
  const [search, setSearch] = useState("");

  const query = useQuery({
    queryKey: ["dirList", search, startDir],
    queryFn: async () => {
      const res = await invoke<DirList>("list_dir", {
        dir: startDir,
        includeFiles: true,
      });

      return {
        files: res.files.filter((v) => v.file_name.includes(search)),
        folders: res.folders.filter((v) => v.folder_name.includes(search)),
      };
    },
    refetchOnReconnect: true,
    refetchOnWindowFocus: false,
    retry: 3,
    staleTime: Infinity,
  });

  useEffect(() => {
    if (query.data) setDirList(query.data);
  }, [query.data]);

  return { dirList, setSearch, search, ...query };
};

export { useGetFiles, useSelectFile, useGetDirList };
