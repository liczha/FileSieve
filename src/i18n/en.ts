/**
 * English strings. This file is the source of truth for the key set -- every
 * other locale is type-checked against it, so adding a key here breaks the
 * build until each translation supplies it.
 */
export const en = {
  appName: "FileSieve",
  tagline: "Find duplicates. Reclaim space. Delete nothing by accident.",

  // Shell
  chooseFolder: "Choose folder…",
  noFolderChosen: "No folder selected",
  scan: "Scan",
  scanning: "Scanning…",
  rescan: "Rescan",
  tabDuplicates: "Duplicates",
  tabSpace: "Space",
  settings: "Scan options",
  language: "语言 / Language",
  theme: "Theme",

  // Scan options
  includeHidden: "Include hidden files",
  followSymlinks: "Follow symlinks",
  minSize: "Minimum file size",
  maxDepth: "Maximum depth",
  excludeGlobs: "Exclude patterns",
  excludeGlobsHint: "One glob per line, e.g. **/node_modules/**",
  extensions: "Only these extensions",
  extensionsHint: "Comma separated, e.g. jpg, png, mp4. Empty means all.",
  unlimited: "Unlimited",

  // Scan results
  filesFound: "files",
  totalSize: "total",
  skipped: "skipped",
  scanErrors: "unreadable",
  elapsed: "in",
  scanErrorsTitle: "Paths that could not be read",

  // Duplicate dimensions
  dimensions: "Compare by",
  dimContent: "Identical content",
  dimContentHelp: "Byte-for-byte identical. The only dimension that is always safe to trust.",
  dimName: "Identical name",
  dimNameHelp: "Same file name, case sensitive.",
  dimNameNormalized: "Similar name",
  dimNameNormalizedHelp: "Ignores case and copy markers: report.pdf = Report (1).pdf.",
  dimNameNoExt: "Same name, any extension",
  dimNameNoExtHelp: "song.wav and song.mp3 group together.",
  dimSize: "Identical size",
  dimSizeHelp: "Weak on its own. Useful combined with a name dimension.",
  dimImageSimilar: "Visually similar images",
  dimImageSimilarHelp: "Perceptual hash. Catches the same photo saved at a different quality.",
  combine: "Match when",
  combineAny: "Any selected dimension matches",
  combineAll: "All selected dimensions match",
  imageThreshold: "Image tolerance",
  imageThresholdHelp: "0 = near identical, 8 = same photo re-encoded, 16+ = loose.",
  findDuplicates: "Find duplicates",
  analyzing: "Analysing…",

  // Duplicate results
  groups: "groups",
  duplicateFiles: "duplicate files",
  reclaimable: "reclaimable",
  noDuplicates: "No duplicates found with these settings.",
  noScanYet: "Choose a folder and run a scan to begin.",
  matchedOn: "Matched on",
  hardlink: "hard link",
  hardlinkHelp: "Shares storage with another file in this group. Deleting it frees nothing.",
  keepRule: "Keep",
  keepNewest: "Newest",
  keepOldest: "Oldest",
  keepShortestPath: "Shallowest path",
  keepLongestPath: "Deepest path",
  keepFirstAlphabetical: "First alphabetically",
  autoSelect: "Auto-select the rest",
  clearSelection: "Clear selection",
  selected: "selected",

  // Space
  topFiles: "Largest files",
  topFolders: "Largest folders",
  byType: "By file type",
  spaceEmpty: "Run a scan to see what is taking up space.",
  ofTotal: "of total",
  files: "files",

  // Deleting
  deleteSelected: "Delete selected",
  deleteMode: "Delete to",
  modeTrash: "System trash (recoverable)",
  modePermanent: "Permanently (not recoverable)",
  dryRun: "Dry run — report only, delete nothing",
  confirmTitle: "Confirm deletion",
  confirmBodyTrash: "{count} files ({size}) will be moved to the system trash.",
  confirmBodyPermanent:
    "{count} files ({size}) will be permanently deleted. This cannot be undone.",
  confirmDryRun: "{count} files ({size}) will be reported. Nothing will be deleted.",
  confirmTypeToProceed: "Type DELETE to confirm",
  cancel: "Cancel",
  confirm: "Confirm",
  deleting: "Deleting…",
  deleteDone: "{ok} deleted, {failed} failed, {size} freed.",
  deleteDoneDry: "{ok} would be deleted, {failed} refused, {size} would be freed.",
  viewLog: "Open operation log",
  restore: "Restore from trash",
  restored: "{count} files restored.",

  // Context menu
  revealInFolder: "Open containing folder",
  openFolder: "Open this folder",
  copyPath: "Copy full path",
  pathCopied: "Path copied to the clipboard.",

  // Misc
  error: "Error",
  dismiss: "Dismiss",
  modified: "modified",
} as const;

export type StringKey = keyof typeof en;

/**
 * The contract every locale must satisfy: the same keys, any string value.
 * Deliberately not `typeof en`, which would pin each value to its English
 * literal and reject every translation.
 */
export type Strings = Record<StringKey, string>;
