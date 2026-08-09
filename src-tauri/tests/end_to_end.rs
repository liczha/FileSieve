//! End-to-end pass over a real directory tree: scan -> detect -> analyse ->
//! delete. Unit tests cover each stage in isolation; this one checks that the
//! stages still agree with each other when handed real files.

use std::fs;
use std::path::Path;

use filesieve_lib::dedupe::{find_duplicates, suggest_deletions};
use filesieve_lib::model::{
    Combine, DeleteMode, DeleteRequest, Dimension, DuplicateRequest, KeepRule, ScanRequest,
};
use filesieve_lib::{actions, scan, sizes};

/// docs/report.pdf, backup/report (1).pdf and backup/report copy.pdf share
/// content; docs/notes.txt and backup/notes.txt share only a name; and
/// photos/big.bin is a large unique file.
fn build_fixture(root: &Path) {
    fs::create_dir_all(root.join("docs")).unwrap();
    fs::create_dir_all(root.join("backup")).unwrap();
    fs::create_dir_all(root.join("photos")).unwrap();

    let report = vec![7u8; 300_000];
    fs::write(root.join("docs/report.pdf"), &report).unwrap();
    fs::write(root.join("backup/report (1).pdf"), &report).unwrap();
    fs::write(root.join("backup/report copy.pdf"), &report).unwrap();

    fs::write(root.join("docs/notes.txt"), vec![1u8; 120_000]).unwrap();
    fs::write(root.join("backup/notes.txt"), vec![2u8; 90_000]).unwrap();

    fs::write(root.join("photos/big.bin"), vec![9u8; 5_000_000]).unwrap();
}

fn scan_request(root: &Path) -> ScanRequest {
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
fn full_pipeline_finds_content_duplicates_and_deletes_safely() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    build_fixture(root);

    // --- scan ---
    let scanned = scan::scan(&scan_request(root), |_, _| {}).unwrap();
    assert_eq!(scanned.summary.file_count, 6);
    assert_eq!(
        scanned.summary.total_size,
        300_000 * 3 + 120_000 + 90_000 + 5_000_000
    );
    assert!(scanned.summary.errors.is_empty());

    // --- duplicates by content ---
    let report = find_duplicates(
        &scanned.files,
        &DuplicateRequest {
            dimensions: vec![Dimension::Content],
            combine: Combine::Any,
            image_threshold: 0,
        },
        |_, _| {},
    )
    .unwrap();

    assert_eq!(
        report.total_groups, 1,
        "only the three report.pdf copies match"
    );
    assert_eq!(report.groups[0].files.len(), 3);
    assert_eq!(report.groups[0].reclaimable, 600_000);

    // --- keep rule picks one survivor per group ---
    let doomed = suggest_deletions(&report.groups, &KeepRule::ShortestPath);
    assert_eq!(doomed.len(), 2);
    assert!(
        doomed.iter().all(|p| p.contains("backup")),
        "the shallowest path (docs/report.pdf) should survive, got {doomed:?}"
    );

    // --- dry run changes nothing ---
    let dry = actions::delete(
        &DeleteRequest {
            paths: doomed.clone(),
            mode: DeleteMode::Trash,
            dry_run: true,
        },
        None,
    );
    assert_eq!(dry.succeeded, 2);
    assert_eq!(dry.freed, 600_000);
    assert!(root.join("backup/report (1).pdf").exists());

    // --- real deletion (permanent, to keep the test off the user's trash) ---
    let done = actions::delete(
        &DeleteRequest {
            paths: doomed,
            mode: DeleteMode::Permanent,
            dry_run: false,
        },
        None,
    );
    assert_eq!(done.succeeded, 2);
    assert_eq!(done.failed, 0);
    assert!(
        root.join("docs/report.pdf").exists(),
        "survivor must remain"
    );
    assert!(!root.join("backup/report (1).pdf").exists());

    // --- a rescan sees the freed space ---
    let after = scan::scan(&scan_request(root), |_, _| {}).unwrap();
    assert_eq!(after.summary.file_count, 4);
    assert_eq!(
        after.summary.total_size,
        scanned.summary.total_size - 600_000
    );
}

#[test]
fn name_dimension_matches_what_content_does_not() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    build_fixture(root);

    let scanned = scan::scan(&scan_request(root), |_, _| {}).unwrap();

    let by_name = find_duplicates(
        &scanned.files,
        &DuplicateRequest {
            dimensions: vec![Dimension::Name],
            combine: Combine::Any,
            image_threshold: 0,
        },
        |_, _| {},
    )
    .unwrap();

    // The two notes.txt files differ in content but share a name.
    assert!(by_name
        .groups
        .iter()
        .any(|g| g.files.iter().all(|f| f.name == "notes.txt") && g.files.len() == 2));
}

#[test]
fn normalized_names_catch_the_copy_suffixes() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    build_fixture(root);

    let scanned = scan::scan(&scan_request(root), |_, _| {}).unwrap();
    let report = find_duplicates(
        &scanned.files,
        &DuplicateRequest {
            dimensions: vec![Dimension::NameNormalized],
            combine: Combine::Any,
            image_threshold: 0,
        },
        |_, _| {},
    )
    .unwrap();

    let reports = report
        .groups
        .iter()
        .find(|g| g.files.iter().any(|f| f.name == "report.pdf"))
        .expect("report.pdf should be grouped with its copies");
    assert_eq!(reports.files.len(), 3);
}

#[test]
fn size_analysis_ranks_the_big_file_first() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    build_fixture(root);

    let scanned = scan::scan(&scan_request(root), |_, _| {}).unwrap();
    let report = sizes::analyze(&scanned.files, &root.display().to_string(), 10, 3);

    assert_eq!(report.largest_files[0].name, "big.bin");
    assert_eq!(report.by_extension[0].ext, "bin");

    let root_node = report
        .folders
        .iter()
        .find(|f| f.path == root.display().to_string())
        .expect("the scan root should appear in the folder list");
    assert_eq!(root_node.size, report.total_size);
}
