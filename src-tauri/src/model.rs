//! Shared data types crossing the Rust <-> UI boundary.
//!
//! Everything here is `serde`-serialisable and uses camelCase on the wire so the
//! TypeScript side can consume it without a translation layer. Keep this file in
//! sync with `src/types.ts`.

use serde::{Deserialize, Serialize};

/// A single file discovered by a scan.
///
/// `id` is the index of the entry inside the scan's file vector. The UI passes
/// ids around instead of paths so that large result sets stay cheap to ship.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FileEntry {
    pub id: u32,
    pub path: String,
    /// File name including extension.
    pub name: String,
    /// Lowercased extension without the dot, empty when the file has none.
    pub ext: String,
    pub size: u64,
    /// Modification time as milliseconds since the Unix epoch, 0 when unknown.
    pub modified_ms: i64,
    /// Device + inode on Unix, `None` on platforms where we cannot get them.
    /// Two entries sharing this value are the same bytes on disk (a hard link),
    /// which is the one case where "duplicate" must not mean "delete one".
    pub inode: Option<String>,
}

/// Which notion of "the same file" the user wants to apply.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Dimension {
    /// Byte-for-byte identical contents.
    Content,
    /// Identical file name, case sensitive.
    Name,
    /// Identical file name ignoring case and copy markers (`foo (1).txt`).
    NameNormalized,
    /// Identical stem, ignoring the extension entirely.
    NameNoExt,
    /// Identical byte length. Weak on its own; useful combined.
    Size,
    /// Visually similar images, compared with a perceptual hash.
    ImageSimilar,
}

/// How to combine several dimensions.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Combine {
    /// Files group together if *any* selected dimension matches (broad).
    Any,
    /// Files group together only if *every* selected dimension matches (strict).
    All,
}

/// Which file in a duplicate group to keep when auto-selecting.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum KeepRule {
    /// Most recently modified.
    Newest,
    /// Least recently modified.
    Oldest,
    /// Fewest path components, then shortest string.
    ShortestPath,
    /// Most path components, then longest string.
    LongestPath,
    /// First when sorted by path.
    FirstAlphabetical,
    /// Anything under this directory wins; falls back to `Newest` inside it.
    PreferredDir(String),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScanRequest {
    pub root: String,
    /// Include dotfiles and platform-hidden entries.
    #[serde(default)]
    pub include_hidden: bool,
    /// Follow symlinked directories. Off by default: it invites cycles and
    /// double-counting.
    #[serde(default)]
    pub follow_symlinks: bool,
    /// Skip files smaller than this. Zero-byte files are always skipped for
    /// duplicate purposes since every empty file "matches" every other one.
    #[serde(default)]
    pub min_size: u64,
    /// Skip files larger than this, when set.
    #[serde(default)]
    pub max_size: Option<u64>,
    /// Directory depth limit relative to the root.
    #[serde(default)]
    pub max_depth: Option<usize>,
    /// Glob patterns matched against the full path; matches are skipped.
    #[serde(default)]
    pub exclude_globs: Vec<String>,
    /// When non-empty, only these (lowercase, dotless) extensions are kept.
    #[serde(default)]
    pub extensions: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ScanSummary {
    pub root: String,
    pub file_count: usize,
    pub total_size: u64,
    /// Entries skipped by the filters (size, extension, glob, hidden).
    pub skipped_count: usize,
    /// Paths we could not read, with the reason. Surfaced rather than swallowed:
    /// a permission error that silently drops half a drive is a correctness bug
    /// from the user's point of view.
    pub errors: Vec<ScanError>,
    pub elapsed_ms: u64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ScanError {
    pub path: String,
    pub message: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ScanProgress {
    pub phase: String,
    pub scanned: usize,
    pub total: usize,
    pub current: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DuplicateRequest {
    pub dimensions: Vec<Dimension>,
    pub combine: Combine,
    /// Maximum Hamming distance between two perceptual hashes for the images to
    /// count as similar. 0 means pixel-layout identical, ~10 is "same photo,
    /// different compression", above ~16 gets noisy.
    #[serde(default = "default_image_threshold")]
    pub image_threshold: u32,
}

fn default_image_threshold() -> u32 {
    8
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DuplicateGroup {
    pub id: u32,
    /// Human-readable explanation of why these files were grouped.
    pub reason: String,
    pub files: Vec<FileEntry>,
    /// Bytes that would be freed by keeping exactly one file in the group.
    pub reclaimable: u64,
    /// Ids of files that share storage with another group member via a hard
    /// link. Deleting these frees nothing, so they are never auto-selected.
    pub hardlinked: Vec<u32>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DuplicateReport {
    pub groups: Vec<DuplicateGroup>,
    pub total_groups: usize,
    pub total_files: usize,
    pub total_reclaimable: u64,
    pub elapsed_ms: u64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FolderNode {
    pub path: String,
    pub name: String,
    /// Total size of everything beneath this folder, recursively.
    pub size: u64,
    pub file_count: usize,
    /// Depth relative to the scan root (root itself is 0).
    pub depth: usize,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExtensionStat {
    pub ext: String,
    pub size: u64,
    pub file_count: usize,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SizeReport {
    pub total_size: u64,
    pub file_count: usize,
    pub largest_files: Vec<FileEntry>,
    pub folders: Vec<FolderNode>,
    pub by_extension: Vec<ExtensionStat>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum DeleteMode {
    /// Move to the OS trash. The default, and recoverable.
    Trash,
    /// Unlink immediately. Not recoverable.
    Permanent,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeleteRequest {
    pub paths: Vec<String>,
    pub mode: DeleteMode,
    /// Report what would happen without touching anything.
    #[serde(default)]
    pub dry_run: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DeleteOutcome {
    pub path: String,
    pub size: u64,
    pub ok: bool,
    pub message: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DeleteReport {
    pub dry_run: bool,
    pub mode: DeleteMode,
    pub succeeded: usize,
    pub failed: usize,
    pub freed: u64,
    pub outcomes: Vec<DeleteOutcome>,
    /// Where the operation log was appended, when one was written.
    pub log_path: Option<String>,
}
