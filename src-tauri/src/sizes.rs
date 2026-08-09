//! Space analysis: what is actually taking up the room.

use std::collections::HashMap;
use std::path::{Path, MAIN_SEPARATOR};

use crate::model::{ExtensionStat, FileEntry, FolderNode, SizeReport};

/// Aggregate a scan into "biggest files", "biggest folders" and "biggest file
/// types".
///
/// Folder sizes are cumulative: every ancestor of a file, up to the scan root,
/// gets credited with its bytes. `max_folder_depth` caps how deep the folder
/// list goes, because a treemap of a source tree twelve levels down is noise.
pub fn analyze(
    files: &[FileEntry],
    root: &str,
    top_files: usize,
    max_folder_depth: usize,
) -> SizeReport {
    let root_path = Path::new(root);

    let mut folder_size: HashMap<String, (u64, usize)> = HashMap::new();
    let mut ext_size: HashMap<String, (u64, usize)> = HashMap::new();
    let mut total_size = 0u64;

    for file in files {
        total_size += file.size;

        let entry = ext_size.entry(file.ext.clone()).or_insert((0, 0));
        entry.0 += file.size;
        entry.1 += 1;

        // Credit every ancestor directory, stopping at the scan root.
        let mut current = Path::new(&file.path).parent();
        while let Some(dir) = current {
            let key = dir.display().to_string();
            let entry = folder_size.entry(key).or_insert((0, 0));
            entry.0 += file.size;
            entry.1 += 1;

            if dir == root_path {
                break;
            }
            current = dir.parent();
        }
    }

    let root_depth = component_count(root_path);
    let mut folders: Vec<FolderNode> = folder_size
        .into_iter()
        .filter_map(|(path, (size, count))| {
            let depth = component_count(Path::new(&path)).saturating_sub(root_depth);
            if depth > max_folder_depth {
                return None;
            }
            Some(FolderNode {
                name: Path::new(&path)
                    .file_name()
                    .map(|n| n.to_string_lossy().to_string())
                    .unwrap_or_else(|| path.clone()),
                path,
                size,
                file_count: count,
                depth,
            })
        })
        .collect();
    folders.sort_by_key(|f| std::cmp::Reverse(f.size));

    let mut by_extension: Vec<ExtensionStat> = ext_size
        .into_iter()
        .map(|(ext, (size, file_count))| ExtensionStat {
            ext,
            size,
            file_count,
        })
        .collect();
    by_extension.sort_by_key(|e| std::cmp::Reverse(e.size));

    let mut largest: Vec<FileEntry> = files.to_vec();
    largest.sort_by_key(|f| std::cmp::Reverse(f.size));
    largest.truncate(top_files);

    SizeReport {
        total_size,
        file_count: files.len(),
        largest_files: largest,
        folders,
        by_extension,
    }
}

fn component_count(path: &Path) -> usize {
    path.display()
        .to_string()
        .matches(['/', MAIN_SEPARATOR])
        .count()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(id: u32, path: &str, size: u64) -> FileEntry {
        let name = path.rsplit('/').next().unwrap().to_string();
        let ext = name
            .rfind('.')
            .filter(|&i| i > 0)
            .map(|i| name[i + 1..].to_lowercase())
            .unwrap_or_default();
        FileEntry {
            id,
            path: path.to_string(),
            name,
            ext,
            size,
            modified_ms: 0,
            inode: None,
        }
    }

    #[test]
    fn folder_sizes_accumulate_up_the_tree() {
        let files = vec![
            entry(0, "/root/a/x.bin", 100),
            entry(1, "/root/a/b/y.bin", 50),
            entry(2, "/root/c/z.bin", 30),
        ];
        let report = analyze(&files, "/root", 10, 10);

        let by_path: HashMap<&str, &FolderNode> = report
            .folders
            .iter()
            .map(|f| (f.path.as_str(), f))
            .collect();

        assert_eq!(by_path["/root"].size, 180);
        assert_eq!(by_path["/root/a"].size, 150);
        assert_eq!(by_path["/root/a/b"].size, 50);
        assert_eq!(by_path["/root/c"].size, 30);
        assert_eq!(report.total_size, 180);
    }

    #[test]
    fn largest_files_are_ranked_and_truncated() {
        let files = vec![
            entry(0, "/root/small.bin", 1),
            entry(1, "/root/huge.bin", 900),
            entry(2, "/root/mid.bin", 50),
        ];
        let report = analyze(&files, "/root", 2, 10);
        assert_eq!(report.largest_files.len(), 2);
        assert_eq!(report.largest_files[0].name, "huge.bin");
        assert_eq!(report.largest_files[1].name, "mid.bin");
    }

    #[test]
    fn extensions_are_aggregated() {
        let files = vec![
            entry(0, "/root/a.mp4", 100),
            entry(1, "/root/b.mp4", 200),
            entry(2, "/root/c.txt", 5),
        ];
        let report = analyze(&files, "/root", 10, 10);
        assert_eq!(report.by_extension[0].ext, "mp4");
        assert_eq!(report.by_extension[0].size, 300);
        assert_eq!(report.by_extension[0].file_count, 2);
    }

    #[test]
    fn folder_depth_limit_is_respected() {
        let files = vec![entry(0, "/root/a/b/c/d/deep.bin", 10)];
        let report = analyze(&files, "/root", 10, 2);
        assert!(report.folders.iter().all(|f| f.depth <= 2));
        assert!(report.folders.iter().any(|f| f.path == "/root"));
    }
}
