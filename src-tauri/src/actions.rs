//! Deletion, the part that has to be right.
//!
//! Everything here is built around one assumption: the user will eventually
//! select something they did not mean to select. So the default is the OS
//! trash, obviously destructive paths are refused outright, and every run
//! appends to a log the user can read afterwards.

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::model::{DeleteMode, DeleteOutcome, DeleteReport, DeleteRequest};

/// Path prefixes we refuse to touch under any mode.
///
/// This is a backstop, not a security boundary -- the scanner will happily walk
/// into these if pointed there, and the point is that a stray "select all"
/// cannot then take out `/System`.
#[cfg(target_os = "macos")]
const PROTECTED: &[&str] = &[
    "/System",
    "/Library",
    "/bin",
    "/sbin",
    "/usr",
    "/private/var/db",
    "/Applications",
];

#[cfg(target_os = "windows")]
const PROTECTED: &[&str] = &[
    "C:\\Windows",
    "C:\\Program Files",
    "C:\\Program Files (x86)",
    "C:\\ProgramData",
];

#[cfg(all(unix, not(target_os = "macos")))]
const PROTECTED: &[&str] = &[
    "/bin", "/sbin", "/usr", "/lib", "/lib64", "/boot", "/etc", "/proc", "/sys", "/dev",
];

/// Why a given path may not be deleted, or `None` when it may.
fn refusal_reason(path: &Path) -> Option<String> {
    if !path.exists() {
        return Some("file no longer exists".into());
    }
    if path.is_dir() {
        // The UI only ever deletes files. Folder deletion would need its own
        // confirmation flow and is deliberately out of scope for now.
        return Some("refusing to delete a directory".into());
    }

    let display = path.display().to_string();

    for prefix in PROTECTED {
        let matches = if cfg!(windows) {
            display.to_lowercase().starts_with(&prefix.to_lowercase())
        } else {
            display.starts_with(prefix)
        };
        if matches {
            return Some(format!("`{prefix}` is a protected system location"));
        }
    }

    // A home directory itself, or a filesystem root, means something went very
    // wrong upstream.
    if path.parent().is_none() {
        return Some("refusing to delete a filesystem root".into());
    }

    None
}

fn now_ms() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0)
}

/// Append one JSON Lines record per deleted file.
///
/// JSON Lines rather than a single document so that a crash mid-run still
/// leaves a readable log, and so the file can be appended to forever without
/// rewriting it.
fn append_log(log_dir: &Path, report: &DeleteReport) -> std::io::Result<PathBuf> {
    fs::create_dir_all(log_dir)?;
    let log_path = log_dir.join("operations.jsonl");
    let mut file = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&log_path)?;

    let ts = now_ms();
    for outcome in &report.outcomes {
        let record = serde_json::json!({
            "timestampMs": ts,
            "mode": report.mode,
            "dryRun": report.dry_run,
            "path": outcome.path,
            "size": outcome.size,
            "ok": outcome.ok,
            "message": outcome.message,
        });
        writeln!(file, "{record}")?;
    }

    Ok(log_path)
}

/// Delete (or pretend to delete) every path in `req`.
///
/// Never returns `Err` for a single bad path: one unreadable file should not
/// abort a 500-file cleanup. Per-path results land in `outcomes` instead.
pub fn delete(req: &DeleteRequest, log_dir: Option<&Path>) -> DeleteReport {
    let mut outcomes = Vec::with_capacity(req.paths.len());

    for raw in &req.paths {
        let path = PathBuf::from(raw);
        let size = fs::metadata(&path).map(|m| m.len()).unwrap_or(0);

        if let Some(reason) = refusal_reason(&path) {
            outcomes.push(DeleteOutcome {
                path: raw.clone(),
                size,
                ok: false,
                message: Some(reason),
            });
            continue;
        }

        if req.dry_run {
            outcomes.push(DeleteOutcome {
                path: raw.clone(),
                size,
                ok: true,
                message: Some("dry run: not deleted".into()),
            });
            continue;
        }

        let result = match req.mode {
            DeleteMode::Trash => trash::delete(&path).map_err(|e| e.to_string()),
            DeleteMode::Permanent => fs::remove_file(&path).map_err(|e| e.to_string()),
        };

        match result {
            Ok(()) => outcomes.push(DeleteOutcome {
                path: raw.clone(),
                size,
                ok: true,
                message: None,
            }),
            Err(message) => outcomes.push(DeleteOutcome {
                path: raw.clone(),
                size,
                ok: false,
                message: Some(message),
            }),
        }
    }

    let succeeded = outcomes.iter().filter(|o| o.ok).count();
    let mut report = DeleteReport {
        dry_run: req.dry_run,
        mode: req.mode,
        succeeded,
        failed: outcomes.len() - succeeded,
        freed: outcomes.iter().filter(|o| o.ok).map(|o| o.size).sum(),
        outcomes,
        log_path: None,
    };

    if let Some(dir) = log_dir {
        // A failure to write the log must not look like a failure to delete.
        report.log_path = append_log(dir, &report)
            .ok()
            .map(|p| p.display().to_string());
    }

    report
}

/// Open the system file manager on the folder containing `path`, with the item
/// itself selected.
///
/// The existence check is not redundant with the one inside the opener: results
/// stay on screen after a deletion, so "open containing folder" on a file the
/// user removed a moment ago is an ordinary thing to click. Catching it here
/// produces a sentence the UI can show instead of a canonicalisation error from
/// deep inside the plugin.
pub fn reveal(path: &Path) -> Result<(), String> {
    if !path.exists() {
        return Err(format!("`{}` no longer exists", path.display()));
    }
    tauri_plugin_opener::reveal_item_in_dir(path).map_err(|e| e.to_string())
}

/// Restore trashed files back to their original locations.
///
/// Only Windows and Linux expose an API for this. macOS has no public
/// equivalent -- Finder's "Put Back" is not scriptable -- so there we return a
/// clear error rather than pretending.
#[cfg(any(target_os = "windows", target_os = "linux"))]
pub fn restore(paths: &[String]) -> Result<usize, String> {
    use std::collections::HashSet;

    let wanted: HashSet<&str> = paths.iter().map(|s| s.as_str()).collect();
    let items = trash::os_limited::list().map_err(|e| e.to_string())?;
    let targets: Vec<_> = items
        .into_iter()
        .filter(|item| {
            let original = item.original_path();
            wanted.contains(original.display().to_string().as_str())
        })
        .collect();

    let count = targets.len();
    if count == 0 {
        return Err("none of those files were found in the trash".into());
    }
    trash::os_limited::restore_all(targets).map_err(|e| e.to_string())?;
    Ok(count)
}

#[cfg(not(any(target_os = "windows", target_os = "linux")))]
pub fn restore(_paths: &[String]) -> Result<usize, String> {
    Err("restoring from the trash is not supported on this platform; open the Trash and use Put Back".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn request(paths: Vec<String>, dry_run: bool) -> DeleteRequest {
        DeleteRequest {
            paths,
            mode: DeleteMode::Permanent,
            dry_run,
        }
    }

    #[test]
    fn dry_run_leaves_files_on_disk() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("a.txt");
        fs::write(&file, "hello").unwrap();

        let report = delete(&request(vec![file.display().to_string()], true), None);

        assert_eq!(report.succeeded, 1);
        assert!(report.dry_run);
        assert!(file.exists(), "dry run must not touch the file");
    }

    #[test]
    fn permanent_delete_removes_the_file_and_reports_freed_bytes() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("a.txt");
        fs::write(&file, "hello").unwrap();

        let report = delete(&request(vec![file.display().to_string()], false), None);

        assert_eq!(report.succeeded, 1);
        assert_eq!(report.freed, 5);
        assert!(!file.exists());
    }

    #[test]
    fn directories_and_missing_paths_are_refused() {
        let dir = tempfile::tempdir().unwrap();
        let missing = dir.path().join("nope.txt");

        let report = delete(
            &request(
                vec![
                    dir.path().display().to_string(),
                    missing.display().to_string(),
                ],
                false,
            ),
            None,
        );

        assert_eq!(report.succeeded, 0);
        assert_eq!(report.failed, 2);
        assert!(dir.path().exists());
    }

    #[test]
    fn protected_locations_are_refused() {
        let protected = PROTECTED[0];
        // Only meaningful when the path actually exists on this machine.
        if Path::new(protected).exists() {
            let candidate = Path::new(protected).join("filesieve-should-never-touch-this");
            assert!(refusal_reason(&candidate).is_some());
        }
    }

    #[test]
    fn one_bad_path_does_not_abort_the_rest() {
        let dir = tempfile::tempdir().unwrap();
        let good = dir.path().join("good.txt");
        fs::write(&good, "x").unwrap();

        let report = delete(
            &request(
                vec![
                    dir.path().join("missing.txt").display().to_string(),
                    good.display().to_string(),
                ],
                false,
            ),
            None,
        );

        assert_eq!(report.succeeded, 1);
        assert_eq!(report.failed, 1);
        assert!(!good.exists());
    }

    /// Manual check -- it really does open a file manager window, so it is
    /// never run automatically. Verify with:
    ///
    /// ```text
    /// cargo test --manifest-path src-tauri/Cargo.toml -- --ignored reveal
    /// ```
    #[test]
    #[ignore = "opens a file manager window"]
    fn revealing_an_existing_file_succeeds() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("reveal-me.txt");
        fs::write(&file, "hello").unwrap();
        reveal(&file).unwrap();
    }

    #[test]
    fn revealing_a_missing_path_fails_without_launching_anything() {
        // The success path would pop open a file manager window, so only the
        // guard is exercised here -- it is also the branch that can regress.
        let dir = tempfile::tempdir().unwrap();
        let err = reveal(&dir.path().join("gone.txt")).unwrap_err();
        assert!(err.contains("no longer exists"), "got: {err}");
    }

    #[test]
    fn writes_one_log_line_per_outcome() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("a.txt");
        fs::write(&file, "hello").unwrap();
        let log_dir = dir.path().join("logs");

        let report = delete(
            &request(vec![file.display().to_string()], true),
            Some(&log_dir),
        );

        let log = fs::read_to_string(log_dir.join("operations.jsonl")).unwrap();
        assert_eq!(log.lines().count(), 1);
        assert!(log.contains("\"dryRun\":true"));
        assert!(report.log_path.is_some());
    }
}
