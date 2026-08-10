/** Thin typed wrappers over the Tauri command surface. */

import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import type {
  DeleteReport,
  DeleteRequest,
  DuplicateReport,
  DuplicateRequest,
  KeepRule,
  ScanProgress,
  ScanRequest,
  ScanSummary,
  SizeReport,
} from "./types";

const PROGRESS_EVENT = "filesieve://progress";

export function scanFolder(request: ScanRequest): Promise<ScanSummary> {
  return invoke("scan_folder", { request });
}

export function findDuplicates(request: DuplicateRequest): Promise<DuplicateReport> {
  return invoke("find_duplicates", { request });
}

export function analyzeSizes(topFiles: number, maxFolderDepth: number): Promise<SizeReport> {
  return invoke("analyze_sizes", { topFiles, maxFolderDepth });
}

export function suggestDeletions(rule: KeepRule): Promise<string[]> {
  return invoke("suggest_deletions", { rule });
}

export function deleteFiles(request: DeleteRequest): Promise<DeleteReport> {
  return invoke("delete_files", { request });
}

export function restoreFiles(paths: string[]): Promise<number> {
  return invoke("restore_files", { paths });
}

export function revealInFolder(path: string): Promise<void> {
  return invoke("reveal_in_folder", { path });
}

export function logPath(): Promise<string | null> {
  return invoke("log_path");
}

export function onProgress(handler: (p: ScanProgress) => void): Promise<UnlistenFn> {
  return listen<ScanProgress>(PROGRESS_EVENT, (event) => handler(event.payload));
}
