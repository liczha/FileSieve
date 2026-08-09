//! Directory walking and metadata collection.

use std::path::Path;
use std::time::{Instant, UNIX_EPOCH};

use globset::{Glob, GlobSet, GlobSetBuilder};
use walkdir::WalkDir;

use crate::model::{FileEntry, ScanError, ScanRequest, ScanSummary};

/// Everything one scan produced. Held in app state so that switching between
/// duplicate detection and size analysis does not re-walk the disk.
pub struct ScanResult {
    pub files: Vec<FileEntry>,
    pub summary: ScanSummary,
}

fn build_globset(patterns: &[String]) -> Result<Option<GlobSet>, String> {
    if patterns.is_empty() {
        return Ok(None);
    }
    let mut builder = GlobSetBuilder::new();
    for p in patterns {
        let glob = Glob::new(p).map_err(|e| format!("invalid exclude pattern `{p}`: {e}"))?;
        builder.add(glob);
    }
    builder
        .build()
        .map(Some)
        .map_err(|e| format!("could not build exclude patterns: {e}"))
}

fn is_hidden(path: &Path) -> bool {
    path.file_name()
        .and_then(|n| n.to_str())
        .map(|n| n.starts_with('.'))
        .unwrap_or(false)
}

/// Device + inode, the only reliable way to tell that two paths are the same
/// bytes on disk. Windows has an equivalent via file ids, but it needs an open
/// handle per file, which is too expensive at scan time; there we return `None`
/// and simply never claim hard-link status.
#[cfg(unix)]
fn inode_key(meta: &std::fs::Metadata) -> Option<String> {
    use std::os::unix::fs::MetadataExt;
    // Only interesting when the file actually has more than one link; otherwise
    // storing it just burns memory.
    if meta.nlink() > 1 {
        Some(format!("{}:{}", meta.dev(), meta.ino()))
    } else {
        None
    }
}

#[cfg(not(unix))]
fn inode_key(_meta: &std::fs::Metadata) -> Option<String> {
    None
}

fn modified_ms(meta: &std::fs::Metadata) -> i64 {
    meta.modified()
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

/// Walk `req.root`, applying the request's filters, and return the surviving
/// files with their metadata.
///
/// `on_progress` is called every 500 files so the UI can show movement without
/// paying for an IPC message per file.
pub fn scan<F>(req: &ScanRequest, mut on_progress: F) -> Result<ScanResult, String>
where
    F: FnMut(usize, &str),
{
    let started = Instant::now();
    let root = Path::new(&req.root);
    if !root.is_dir() {
        return Err(format!("`{}` is not a directory", req.root));
    }

    let excludes = build_globset(&req.exclude_globs)?;
    let ext_filter: Vec<String> = req
        .extensions
        .iter()
        .map(|e| e.trim_start_matches('.').to_lowercase())
        .filter(|e| !e.is_empty())
        .collect();

    let mut files: Vec<FileEntry> = Vec::new();
    let mut errors: Vec<ScanError> = Vec::new();
    let mut skipped = 0usize;
    let mut total_size = 0u64;

    let mut walker = WalkDir::new(root).follow_links(req.follow_symlinks);
    if let Some(depth) = req.max_depth {
        walker = walker.max_depth(depth);
    }

    for entry in walker.into_iter().filter_entry(|e| {
        // Prune hidden directories up front rather than filtering their contents
        // one by one -- a `.git` folder can easily outnumber the real files.
        if e.depth() == 0 {
            return true;
        }
        if !req.include_hidden && is_hidden(e.path()) {
            return false;
        }
        if e.file_type().is_dir() {
            if let Some(set) = &excludes {
                if set.is_match(e.path()) {
                    return false;
                }
            }
        }
        true
    }) {
        let entry = match entry {
            Ok(e) => e,
            Err(err) => {
                errors.push(ScanError {
                    path: err
                        .path()
                        .map(|p| p.display().to_string())
                        .unwrap_or_default(),
                    message: err.to_string(),
                });
                continue;
            }
        };

        if !entry.file_type().is_file() {
            continue;
        }

        let path = entry.path();

        if let Some(set) = &excludes {
            if set.is_match(path) {
                skipped += 1;
                continue;
            }
        }

        let meta = match entry.metadata() {
            Ok(m) => m,
            Err(err) => {
                errors.push(ScanError {
                    path: path.display().to_string(),
                    message: err.to_string(),
                });
                continue;
            }
        };

        let size = meta.len();
        if size < req.min_size.max(1) {
            // `.max(1)` drops zero-byte files: they match every other empty file
            // on content and produce enormous, useless duplicate groups.
            skipped += 1;
            continue;
        }
        if let Some(max) = req.max_size {
            if size > max {
                skipped += 1;
                continue;
            }
        }

        let name = entry.file_name().to_string_lossy().to_string();
        let ext = path
            .extension()
            .and_then(|e| e.to_str())
            .map(|e| e.to_lowercase())
            .unwrap_or_default();

        if !ext_filter.is_empty() && !ext_filter.contains(&ext) {
            skipped += 1;
            continue;
        }

        total_size += size;
        files.push(FileEntry {
            id: files.len() as u32,
            path: path.display().to_string(),
            name,
            ext,
            size,
            modified_ms: modified_ms(&meta),
            inode: inode_key(&meta),
        });

        if files.len() % 500 == 0 {
            on_progress(files.len(), &path.display().to_string());
        }
    }

    on_progress(files.len(), "");

    let summary = ScanSummary {
        root: req.root.clone(),
        file_count: files.len(),
        total_size,
        skipped_count: skipped,
        errors,
        elapsed_ms: started.elapsed().as_millis() as u64,
    };

    Ok(ScanResult { files, summary })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn write(dir: &Path, name: &str, contents: &str) {
        let p = dir.join(name);
        if let Some(parent) = p.parent() {
            fs::create_dir_all(parent).unwrap();
        }
        fs::write(p, contents).unwrap();
    }

    fn req(root: &Path) -> ScanRequest {
        ScanRequest {
            root: root.display().to_string(),
            include_hidden: false,
            follow_symlinks: false,
            min_size: 0,
            max_size: None,
            max_depth: None,
            exclude_globs: vec![],
            extensions: vec![],
        }
    }

    #[test]
    fn collects_files_and_skips_hidden_and_empty() {
        let dir = tempfile::tempdir().unwrap();
        write(dir.path(), "a.txt", "hello");
        write(dir.path(), "nested/b.txt", "world");
        write(dir.path(), ".secret/c.txt", "hidden");
        write(dir.path(), "empty.txt", "");

        let result = scan(&req(dir.path()), |_, _| {}).unwrap();
        let mut names: Vec<_> = result.files.iter().map(|f| f.name.clone()).collect();
        names.sort();

        assert_eq!(names, vec!["a.txt", "b.txt"]);
        assert_eq!(result.summary.total_size, 10);
    }

    #[test]
    fn honours_extension_and_glob_filters() {
        let dir = tempfile::tempdir().unwrap();
        write(dir.path(), "keep.txt", "aaa");
        write(dir.path(), "drop.md", "aaa");
        write(dir.path(), "node_modules/dep.txt", "aaa");

        let mut r = req(dir.path());
        r.extensions = vec!["txt".into()];
        r.exclude_globs = vec!["**/node_modules/**".into()];

        let result = scan(&r, |_, _| {}).unwrap();
        assert_eq!(result.files.len(), 1);
        assert_eq!(result.files[0].name, "keep.txt");
    }

    #[test]
    fn rejects_a_non_directory_root() {
        let dir = tempfile::tempdir().unwrap();
        write(dir.path(), "a.txt", "hello");
        let mut r = req(dir.path());
        r.root = dir.path().join("a.txt").display().to_string();
        assert!(scan(&r, |_, _| {}).is_err());
    }
}
