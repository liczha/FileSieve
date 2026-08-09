//! Duplicate detection across several independent notions of "same file".

use std::collections::HashMap;
use std::path::Path;
use std::time::Instant;

use rayon::prelude::*;

use crate::hash::{full_hash, hamming, is_image, perceptual_hash, sample_hash};
use crate::model::{
    Combine, Dimension, DuplicateGroup, DuplicateReport, DuplicateRequest, FileEntry, KeepRule,
};

/// Disjoint-set forest, used to merge files linked by *any* matching dimension.
struct DisjointSet {
    parent: Vec<usize>,
    rank: Vec<u8>,
}

impl DisjointSet {
    fn new(n: usize) -> Self {
        Self {
            parent: (0..n).collect(),
            rank: vec![0; n],
        }
    }

    fn find(&mut self, mut x: usize) -> usize {
        while self.parent[x] != x {
            self.parent[x] = self.parent[self.parent[x]]; // path halving
            x = self.parent[x];
        }
        x
    }

    fn union(&mut self, a: usize, b: usize) {
        let (ra, rb) = (self.find(a), self.find(b));
        if ra == rb {
            return;
        }
        match self.rank[ra].cmp(&self.rank[rb]) {
            std::cmp::Ordering::Less => self.parent[ra] = rb,
            std::cmp::Ordering::Greater => self.parent[rb] = ra,
            std::cmp::Ordering::Equal => {
                self.parent[rb] = ra;
                self.rank[ra] += 1;
            }
        }
    }
}

/// Strip the markers file managers add when they copy something, so that
/// `Report (1).pdf`, `Report copy.pdf` and `Report 的副本.pdf` all normalise to
/// `report`.
///
/// Deliberately conservative: a trailing `_2` or ` 2` is left alone because
/// those are far more often part of a real name (`chapter 2`) than a copy
/// marker.
pub fn normalize_stem(stem: &str) -> String {
    let mut s = stem.trim().to_lowercase();

    // Repeat, because file managers happily stack markers: `foo copy (2)`.
    loop {
        let before = s.len();

        // Trailing `(n)` / `（n）`, optionally space-separated.
        let trimmed = s.trim_end();
        if let Some(open) = trimmed.rfind(['(', '（']) {
            let inner = &trimmed[open + trimmed[open..].chars().next().unwrap().len_utf8()..];
            let inner = inner.trim_end_matches([')', '）']);
            if trimmed.ends_with([')', '）'])
                && !inner.is_empty()
                && inner.chars().all(|c| c.is_ascii_digit())
            {
                s = trimmed[..open].trim_end().to_string();
            }
        }

        for marker in [
            " - copy",
            "-copy",
            "_copy",
            " copy",
            "的副本",
            " 副本",
            "-副本",
            "_副本",
            "副本",
            " - 复制",
            "-复制",
            " 复制",
        ] {
            if let Some(rest) = s.strip_suffix(marker) {
                s = rest.trim_end().to_string();
                break;
            }
        }

        if s.len() == before {
            break;
        }
    }

    s
}

fn stem_of(name: &str) -> &str {
    match name.rfind('.') {
        // A leading dot is the whole name (`.gitignore`), not an extension.
        Some(i) if i > 0 => &name[..i],
        _ => name,
    }
}

/// Content digests, computed only for files that could possibly collide.
///
/// Runs the three-stage funnel: files with a unique length are dropped without
/// any I/O, survivors are compared on an 8 KiB sample, and only the remaining
/// candidates are read in full.
fn content_keys<F>(files: &[FileEntry], mut on_progress: F) -> HashMap<u32, [u8; 32]>
where
    F: FnMut(usize, usize),
{
    let mut by_size: HashMap<u64, Vec<&FileEntry>> = HashMap::new();
    for f in files {
        by_size.entry(f.size).or_default().push(f);
    }

    let candidates: Vec<&FileEntry> = by_size
        .into_values()
        .filter(|group| group.len() > 1)
        .flatten()
        .collect();

    if candidates.is_empty() {
        return HashMap::new();
    }

    on_progress(0, candidates.len());

    let sampled: Vec<(&FileEntry, [u8; 32])> = candidates
        .par_iter()
        .filter_map(|f| {
            sample_hash(Path::new(&f.path), f.size)
                .ok()
                .map(|h| (*f, h))
        })
        .collect();

    let mut by_sample: HashMap<([u8; 32], u64), Vec<&FileEntry>> = HashMap::new();
    for (f, h) in sampled {
        by_sample.entry((h, f.size)).or_default().push(f);
    }

    let finalists: Vec<&FileEntry> = by_sample
        .into_values()
        .filter(|group| group.len() > 1)
        .flatten()
        .collect();

    on_progress(candidates.len() / 2, candidates.len());

    let result: HashMap<u32, [u8; 32]> = finalists
        .par_iter()
        .filter_map(|f| full_hash(Path::new(&f.path)).ok().map(|h| (f.id, h)))
        .collect();

    on_progress(candidates.len(), candidates.len());
    result
}

/// Pairs of image indices whose perceptual hashes are within `threshold` bits.
fn similar_image_pairs(files: &[FileEntry], threshold: u32) -> Vec<(usize, usize)> {
    let images: Vec<(usize, u64)> = files
        .par_iter()
        .enumerate()
        .filter(|(_, f)| is_image(&f.ext))
        .filter_map(|(i, f)| perceptual_hash(Path::new(&f.path)).ok().map(|h| (i, h)))
        .collect();

    // O(n^2) over images only. Fine into the tens of thousands; a BK-tree would
    // be the next step if that ever stops being true.
    (0..images.len())
        .into_par_iter()
        .flat_map_iter(|a| {
            let images = &images;
            ((a + 1)..images.len()).filter_map(move |b| {
                if hamming(images[a].1, images[b].1) <= threshold {
                    Some((images[a].0, images[b].0))
                } else {
                    None
                }
            })
        })
        .collect()
}

fn dimension_code(d: Dimension) -> &'static str {
    match d {
        Dimension::Content => "content",
        Dimension::Name => "name",
        Dimension::NameNormalized => "nameNormalized",
        Dimension::NameNoExt => "nameNoExt",
        Dimension::Size => "size",
        Dimension::ImageSimilar => "imageSimilar",
    }
}

/// Key for one file under one key-based dimension.
///
/// `None` means "this file cannot match anything on this dimension" -- either
/// because we never hashed it, or because the dimension is not key-based.
fn key_for(file: &FileEntry, dim: Dimension, content: &HashMap<u32, [u8; 32]>) -> Option<String> {
    match dim {
        Dimension::Content => content.get(&file.id).map(hex),
        Dimension::Name => Some(file.name.clone()),
        Dimension::NameNormalized => {
            let mut k = normalize_stem(stem_of(&file.name));
            k.push('.');
            k.push_str(&file.ext);
            Some(k)
        }
        Dimension::NameNoExt => Some(normalize_stem(stem_of(&file.name))),
        Dimension::Size => Some(file.size.to_string()),
        Dimension::ImageSimilar => None,
    }
}

fn hex(bytes: &[u8; 32]) -> String {
    let mut s = String::with_capacity(64);
    for b in bytes {
        s.push_str(&format!("{b:02x}"));
    }
    s
}

/// Group `files` according to `req`.
///
/// `on_progress(done, total)` reports hashing progress, which dominates the
/// runtime whenever the content dimension is selected.
pub fn find_duplicates<F>(
    files: &[FileEntry],
    req: &DuplicateRequest,
    on_progress: F,
) -> Result<DuplicateReport, String>
where
    F: FnMut(usize, usize),
{
    let started = Instant::now();

    if req.dimensions.is_empty() {
        return Err("select at least one comparison dimension".into());
    }

    let needs_content = req.dimensions.contains(&Dimension::Content);
    let needs_images = req.dimensions.contains(&Dimension::ImageSimilar);

    let content = if needs_content {
        content_keys(files, on_progress)
    } else {
        HashMap::new()
    };

    let key_dims: Vec<Dimension> = req
        .dimensions
        .iter()
        .copied()
        .filter(|d| *d != Dimension::ImageSimilar)
        .collect();

    let clusters: Vec<Vec<usize>> = match req.combine {
        Combine::All => {
            // Every dimension must agree: build one composite key per file and
            // group on it. A file missing any component (e.g. never hashed) is
            // dropped, which is correct -- it cannot satisfy all dimensions.
            let mut buckets: HashMap<String, Vec<usize>> = HashMap::new();
            'outer: for (i, f) in files.iter().enumerate() {
                let mut composite = String::new();
                for d in &key_dims {
                    match key_for(f, *d, &content) {
                        Some(k) => {
                            composite.push_str(&k);
                            composite.push('\u{1}');
                        }
                        None => continue 'outer,
                    }
                }
                buckets.entry(composite).or_default().push(i);
            }

            let mut out: Vec<Vec<usize>> = Vec::new();
            for bucket in buckets.into_values().filter(|b| b.len() > 1) {
                if needs_images {
                    // Refine each composite bucket by visual similarity.
                    let subset: Vec<FileEntry> = bucket.iter().map(|&i| files[i].clone()).collect();
                    let pairs = similar_image_pairs(&subset, req.image_threshold);
                    let mut dsu = DisjointSet::new(subset.len());
                    for (a, b) in pairs {
                        dsu.union(a, b);
                    }
                    let mut sub: HashMap<usize, Vec<usize>> = HashMap::new();
                    for (local, &global) in bucket.iter().enumerate() {
                        let root = dsu.find(local);
                        sub.entry(root).or_default().push(global);
                    }
                    out.extend(sub.into_values().filter(|g| g.len() > 1));
                } else {
                    out.push(bucket);
                }
            }
            out
        }
        Combine::Any => {
            // Any dimension is enough: union everything that agrees anywhere.
            let mut dsu = DisjointSet::new(files.len());

            for d in &key_dims {
                let mut buckets: HashMap<String, usize> = HashMap::new();
                for (i, f) in files.iter().enumerate() {
                    if let Some(k) = key_for(f, *d, &content) {
                        match buckets.get(&k) {
                            Some(&first) => dsu.union(first, i),
                            None => {
                                buckets.insert(k, i);
                            }
                        }
                    }
                }
            }

            if needs_images {
                for (a, b) in similar_image_pairs(files, req.image_threshold) {
                    dsu.union(a, b);
                }
            }

            let mut buckets: HashMap<usize, Vec<usize>> = HashMap::new();
            for i in 0..files.len() {
                let root = dsu.find(i);
                buckets.entry(root).or_default().push(i);
            }
            buckets.into_values().filter(|g| g.len() > 1).collect()
        }
    };

    let reason = req
        .dimensions
        .iter()
        .map(|d| dimension_code(*d))
        .collect::<Vec<_>>()
        .join(",");

    let mut groups: Vec<DuplicateGroup> = clusters
        .into_iter()
        .map(|mut indices| {
            indices.sort_by(|&a, &b| files[a].path.cmp(&files[b].path));
            let members: Vec<FileEntry> = indices.iter().map(|&i| files[i].clone()).collect();

            let total: u64 = members.iter().map(|f| f.size).sum();
            let largest = members.iter().map(|f| f.size).max().unwrap_or(0);

            // Files sharing an inode with another member already share storage;
            // removing one frees nothing.
            let mut inode_counts: HashMap<&str, usize> = HashMap::new();
            for f in &members {
                if let Some(ino) = &f.inode {
                    *inode_counts.entry(ino.as_str()).or_insert(0) += 1;
                }
            }
            let hardlinked: Vec<u32> = members
                .iter()
                .filter(|f| {
                    f.inode
                        .as_deref()
                        .and_then(|i| inode_counts.get(i))
                        .is_some_and(|&c| c > 1)
                })
                .map(|f| f.id)
                .collect();

            DuplicateGroup {
                id: 0,
                reason: reason.clone(),
                files: members,
                // Conservative: assumes the largest file is the one kept.
                reclaimable: total.saturating_sub(largest),
                hardlinked,
            }
        })
        .collect();

    groups.sort_by_key(|g| std::cmp::Reverse(g.reclaimable));
    for (i, g) in groups.iter_mut().enumerate() {
        g.id = i as u32;
    }

    Ok(DuplicateReport {
        total_groups: groups.len(),
        total_files: groups.iter().map(|g| g.files.len()).sum(),
        total_reclaimable: groups.iter().map(|g| g.reclaimable).sum(),
        elapsed_ms: started.elapsed().as_millis() as u64,
        groups,
    })
}

/// Pick the survivor of a group under `rule` and return the paths of the rest.
///
/// Hard-linked members are never proposed for deletion: they cost no extra
/// storage, so removing them is all risk and no gain.
pub fn suggest_deletions(groups: &[DuplicateGroup], rule: &KeepRule) -> Vec<String> {
    let mut out = Vec::new();

    for group in groups {
        let mut candidates: Vec<&FileEntry> = group
            .files
            .iter()
            .filter(|f| !group.hardlinked.contains(&f.id))
            .collect();

        if candidates.len() < 2 {
            continue;
        }

        let keep_index = match rule {
            KeepRule::Newest => arg_best(&candidates, |a, b| a.modified_ms > b.modified_ms),
            KeepRule::Oldest => arg_best(&candidates, |a, b| a.modified_ms < b.modified_ms),
            KeepRule::ShortestPath => arg_best(&candidates, |a, b| path_rank(a) < path_rank(b)),
            KeepRule::LongestPath => arg_best(&candidates, |a, b| path_rank(a) > path_rank(b)),
            KeepRule::FirstAlphabetical => arg_best(&candidates, |a, b| a.path < b.path),
            KeepRule::PreferredDir(dir) => {
                let preferred = |f: &FileEntry| f.path.starts_with(dir.as_str());
                arg_best(&candidates, |a, b| match (preferred(a), preferred(b)) {
                    (true, false) => true,
                    (false, true) => false,
                    // Inside (or outside) the preferred directory, newest wins.
                    _ => a.modified_ms > b.modified_ms,
                })
            }
        };

        candidates.remove(keep_index);
        out.extend(candidates.into_iter().map(|f| f.path.clone()));
    }

    out
}

fn arg_best<F>(items: &[&FileEntry], better: F) -> usize
where
    F: Fn(&FileEntry, &FileEntry) -> bool,
{
    let mut best = 0;
    for i in 1..items.len() {
        if better(items[i], items[best]) {
            best = i;
        }
    }
    best
}

/// Depth first, then string length -- `/a/b.txt` beats `/a/very/deep/b.txt`.
fn path_rank(f: &FileEntry) -> (usize, usize) {
    (f.path.matches(['/', '\\']).count(), f.path.chars().count())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(id: u32, path: &str, size: u64, modified_ms: i64) -> FileEntry {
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
            modified_ms,
            inode: None,
        }
    }

    #[test]
    fn normalizes_copy_markers() {
        assert_eq!(normalize_stem("Report (1)"), "report");
        assert_eq!(normalize_stem("Report (12)"), "report");
        assert_eq!(normalize_stem("Report copy"), "report");
        assert_eq!(normalize_stem("Report - Copy"), "report");
        assert_eq!(normalize_stem("报告 的副本"), "报告");
        assert_eq!(normalize_stem("Report copy (2)"), "report");
    }

    #[test]
    fn leaves_real_names_alone() {
        assert_eq!(normalize_stem("chapter 2"), "chapter 2");
        assert_eq!(normalize_stem("budget_2024"), "budget_2024");
        // Not a copy marker: the parenthesised part is not purely numeric.
        assert_eq!(normalize_stem("photo (draft)"), "photo (draft)");
    }

    #[test]
    fn stem_keeps_dotfiles_intact() {
        assert_eq!(stem_of(".gitignore"), ".gitignore");
        assert_eq!(stem_of("a.tar.gz"), "a.tar");
        assert_eq!(stem_of("noext"), "noext");
    }

    #[test]
    fn groups_by_name_and_ignores_singletons() {
        let files = vec![
            entry(0, "/a/report.pdf", 10, 100),
            entry(1, "/b/report.pdf", 20, 200),
            entry(2, "/c/unique.pdf", 30, 300),
        ];
        let req = DuplicateRequest {
            dimensions: vec![Dimension::Name],
            combine: Combine::Any,
            image_threshold: 0,
        };
        let report = find_duplicates(&files, &req, |_, _| {}).unwrap();
        assert_eq!(report.total_groups, 1);
        assert_eq!(report.groups[0].files.len(), 2);
        // Keeping the 20-byte file frees the 10-byte one.
        assert_eq!(report.groups[0].reclaimable, 10);
    }

    #[test]
    fn combine_all_is_stricter_than_combine_any() {
        let files = vec![
            entry(0, "/a/report.pdf", 10, 100),
            entry(1, "/b/report.pdf", 99, 200),
        ];
        let dims = vec![Dimension::Name, Dimension::Size];

        let any = find_duplicates(
            &files,
            &DuplicateRequest {
                dimensions: dims.clone(),
                combine: Combine::Any,
                image_threshold: 0,
            },
            |_, _| {},
        )
        .unwrap();
        assert_eq!(any.total_groups, 1, "same name is enough for `any`");

        let all = find_duplicates(
            &files,
            &DuplicateRequest {
                dimensions: dims,
                combine: Combine::All,
                image_threshold: 0,
            },
            |_, _| {},
        )
        .unwrap();
        assert_eq!(all.total_groups, 0, "sizes differ, so `all` must not match");
    }

    #[test]
    fn normalized_names_match_across_copy_markers() {
        let files = vec![
            entry(0, "/a/report.pdf", 10, 100),
            entry(1, "/a/report (1).pdf", 10, 200),
        ];
        let report = find_duplicates(
            &files,
            &DuplicateRequest {
                dimensions: vec![Dimension::NameNormalized],
                combine: Combine::Any,
                image_threshold: 0,
            },
            |_, _| {},
        )
        .unwrap();
        assert_eq!(report.total_groups, 1);
    }

    #[test]
    fn detects_identical_content_on_disk() {
        let dir = tempfile::tempdir().unwrap();
        let paths = ["one.bin", "two.bin", "other.bin"];
        std::fs::write(dir.path().join(paths[0]), vec![3u8; 50_000]).unwrap();
        std::fs::write(dir.path().join(paths[1]), vec![3u8; 50_000]).unwrap();
        std::fs::write(dir.path().join(paths[2]), vec![4u8; 50_000]).unwrap();

        let files: Vec<FileEntry> = paths
            .iter()
            .enumerate()
            .map(|(i, name)| {
                entry(
                    i as u32,
                    dir.path().join(name).to_str().unwrap(),
                    50_000,
                    i as i64,
                )
            })
            .collect();

        let report = find_duplicates(
            &files,
            &DuplicateRequest {
                dimensions: vec![Dimension::Content],
                combine: Combine::Any,
                image_threshold: 0,
            },
            |_, _| {},
        )
        .unwrap();

        assert_eq!(report.total_groups, 1);
        assert_eq!(report.groups[0].files.len(), 2);
    }

    #[test]
    fn keep_rules_choose_the_expected_survivor() {
        let files = vec![
            entry(0, "/deep/nested/report.pdf", 10, 500),
            entry(1, "/report.pdf", 10, 100),
        ];
        let report = find_duplicates(
            &files,
            &DuplicateRequest {
                dimensions: vec![Dimension::Name],
                combine: Combine::Any,
                image_threshold: 0,
            },
            |_, _| {},
        )
        .unwrap();

        let newest = suggest_deletions(&report.groups, &KeepRule::Newest);
        assert_eq!(newest, vec!["/report.pdf"]);

        let shortest = suggest_deletions(&report.groups, &KeepRule::ShortestPath);
        assert_eq!(shortest, vec!["/deep/nested/report.pdf"]);

        let preferred = suggest_deletions(&report.groups, &KeepRule::PreferredDir("/deep".into()));
        assert_eq!(preferred, vec!["/report.pdf"]);
    }

    #[test]
    fn hardlinked_members_are_never_proposed_for_deletion() {
        let mut files = vec![
            entry(0, "/a/report.pdf", 10, 100),
            entry(1, "/b/report.pdf", 10, 200),
        ];
        files[0].inode = Some("1:42".into());
        files[1].inode = Some("1:42".into());

        let report = find_duplicates(
            &files,
            &DuplicateRequest {
                dimensions: vec![Dimension::Name],
                combine: Combine::Any,
                image_threshold: 0,
            },
            |_, _| {},
        )
        .unwrap();

        assert_eq!(report.groups[0].hardlinked.len(), 2);
        assert!(suggest_deletions(&report.groups, &KeepRule::Newest).is_empty());
    }

    #[test]
    fn rejects_an_empty_dimension_list() {
        let req = DuplicateRequest {
            dimensions: vec![],
            combine: Combine::Any,
            image_threshold: 0,
        };
        assert!(find_duplicates(&[], &req, |_, _| {}).is_err());
    }
}
