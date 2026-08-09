/**
 * Mirror of `src-tauri/src/model.rs`. Keep the two in sync -- the Rust side
 * serialises with `rename_all = "camelCase"`, so field names match exactly.
 */

export interface FileEntry {
  id: number;
  path: string;
  name: string;
  ext: string;
  size: number;
  modifiedMs: number;
  inode: string | null;
}

export type Dimension =
  | "content"
  | "name"
  | "nameNormalized"
  | "nameNoExt"
  | "size"
  | "imageSimilar";

export type Combine = "any" | "all";

export type KeepRule =
  | "newest"
  | "oldest"
  | "shortestPath"
  | "longestPath"
  | "firstAlphabetical"
  | { preferredDir: string };

export interface ScanRequest {
  root: string;
  includeHidden: boolean;
  followSymlinks: boolean;
  minSize: number;
  maxSize: number | null;
  maxDepth: number | null;
  excludeGlobs: string[];
  extensions: string[];
}

export interface ScanError {
  path: string;
  message: string;
}

export interface ScanSummary {
  root: string;
  fileCount: number;
  totalSize: number;
  skippedCount: number;
  errors: ScanError[];
  elapsedMs: number;
}

export interface ScanProgress {
  phase: "scanning" | "hashing";
  scanned: number;
  total: number;
  current: string;
}

export interface DuplicateRequest {
  dimensions: Dimension[];
  combine: Combine;
  imageThreshold: number;
}

export interface DuplicateGroup {
  id: number;
  /** Comma-separated dimension codes, localised by the UI. */
  reason: string;
  files: FileEntry[];
  reclaimable: number;
  hardlinked: number[];
}

export interface DuplicateReport {
  groups: DuplicateGroup[];
  totalGroups: number;
  totalFiles: number;
  totalReclaimable: number;
  elapsedMs: number;
}

export interface FolderNode {
  path: string;
  name: string;
  size: number;
  fileCount: number;
  depth: number;
}

export interface ExtensionStat {
  ext: string;
  size: number;
  fileCount: number;
}

export interface SizeReport {
  totalSize: number;
  fileCount: number;
  largestFiles: FileEntry[];
  folders: FolderNode[];
  byExtension: ExtensionStat[];
}

export type DeleteMode = "trash" | "permanent";

export interface DeleteRequest {
  paths: string[];
  mode: DeleteMode;
  dryRun: boolean;
}

export interface DeleteOutcome {
  path: string;
  size: number;
  ok: boolean;
  message: string | null;
}

export interface DeleteReport {
  dryRun: boolean;
  mode: DeleteMode;
  succeeded: number;
  failed: number;
  freed: number;
  outcomes: DeleteOutcome[];
  logPath: string | null;
}
