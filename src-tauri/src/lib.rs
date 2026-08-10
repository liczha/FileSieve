//! Tauri command surface: the bridge between the UI and the engine.

pub mod actions;
pub mod dedupe;
pub mod hash;
pub mod model;
pub mod scan;
pub mod sizes;

use std::sync::{Arc, Mutex};

use tauri::{AppHandle, Emitter, Manager, State};

use model::{
    DeleteReport, DeleteRequest, DuplicateGroup, DuplicateReport, DuplicateRequest, FileEntry,
    KeepRule, ScanProgress, ScanSummary, SizeReport,
};

/// Event name the UI listens on for scan and hashing progress.
const PROGRESS_EVENT: &str = "filesieve://progress";

/// Results are cached so that switching tabs, changing a keep rule or
/// re-grouping on different dimensions never re-walks the disk. Only a new scan
/// does.
#[derive(Default)]
struct AppState {
    root: String,
    files: Arc<Vec<FileEntry>>,
    duplicates: Vec<DuplicateGroup>,
}

type SharedState = Mutex<AppState>;

fn emit_progress(app: &AppHandle, phase: &str, scanned: usize, total: usize, current: &str) {
    // Progress is advisory: if the UI has gone away there is nothing useful to
    // do about it, and failing the scan over a dropped event would be absurd.
    let _ = app.emit(
        PROGRESS_EVENT,
        ScanProgress {
            phase: phase.to_string(),
            scanned,
            total,
            current: current.to_string(),
        },
    );
}

#[tauri::command]
async fn scan_folder(
    app: AppHandle,
    state: State<'_, SharedState>,
    request: model::ScanRequest,
) -> Result<ScanSummary, String> {
    let handle = app.clone();
    let result = tauri::async_runtime::spawn_blocking(move || {
        scan::scan(&request, |count, current| {
            emit_progress(&handle, "scanning", count, 0, current);
        })
    })
    .await
    .map_err(|e| format!("scan task failed: {e}"))??;

    let summary = result.summary.clone();
    {
        let mut guard = state.lock().map_err(|_| "state lock poisoned")?;
        guard.root = summary.root.clone();
        guard.files = Arc::new(result.files);
        guard.duplicates.clear();
    }
    Ok(summary)
}

#[tauri::command]
async fn find_duplicates(
    app: AppHandle,
    state: State<'_, SharedState>,
    request: DuplicateRequest,
) -> Result<DuplicateReport, String> {
    let files = {
        let guard = state.lock().map_err(|_| "state lock poisoned")?;
        Arc::clone(&guard.files)
    };
    if files.is_empty() {
        return Err("scan a folder first".into());
    }

    let handle = app.clone();
    let report = tauri::async_runtime::spawn_blocking(move || {
        dedupe::find_duplicates(&files, &request, |done, total| {
            emit_progress(&handle, "hashing", done, total, "");
        })
    })
    .await
    .map_err(|e| format!("duplicate task failed: {e}"))??;

    {
        let mut guard = state.lock().map_err(|_| "state lock poisoned")?;
        guard.duplicates = report.groups.clone();
    }
    Ok(report)
}

#[tauri::command]
fn analyze_sizes(
    state: State<'_, SharedState>,
    top_files: usize,
    max_folder_depth: usize,
) -> Result<SizeReport, String> {
    let guard = state.lock().map_err(|_| "state lock poisoned")?;
    if guard.files.is_empty() {
        return Err("scan a folder first".into());
    }
    Ok(sizes::analyze(
        &guard.files,
        &guard.root,
        top_files,
        max_folder_depth,
    ))
}

/// Paths that the given keep rule would leave behind, for the most recent
/// duplicate report.
#[tauri::command]
fn suggest_deletions(state: State<'_, SharedState>, rule: KeepRule) -> Result<Vec<String>, String> {
    let guard = state.lock().map_err(|_| "state lock poisoned")?;
    if guard.duplicates.is_empty() {
        return Err("run duplicate detection first".into());
    }
    Ok(dedupe::suggest_deletions(&guard.duplicates, &rule))
}

#[tauri::command]
async fn delete_files(app: AppHandle, request: DeleteRequest) -> Result<DeleteReport, String> {
    let log_dir = app.path().app_data_dir().ok();
    tauri::async_runtime::spawn_blocking(move || actions::delete(&request, log_dir.as_deref()))
        .await
        .map_err(|e| format!("delete task failed: {e}"))
}

#[tauri::command]
fn restore_files(paths: Vec<String>) -> Result<usize, String> {
    actions::restore(&paths)
}

/// Absolute path of the operation log, so the UI can offer to open it.
#[tauri::command]
fn log_path(app: AppHandle) -> Option<String> {
    app.path()
        .app_data_dir()
        .ok()
        .map(|dir| dir.join("operations.jsonl").display().to_string())
}

/// Show a file in the OS file manager, opening its containing folder.
///
/// Calls the opener plugin's Rust API rather than exposing the plugin's own
/// command to the UI, so the frontend still holds no permission that reaches
/// the filesystem on its own.
#[tauri::command]
async fn reveal_in_folder(path: String) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || actions::reveal(std::path::Path::new(&path)))
        .await
        .map_err(|e| format!("reveal task failed: {e}"))?
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .manage(SharedState::default())
        .invoke_handler(tauri::generate_handler![
            scan_folder,
            find_duplicates,
            analyze_sizes,
            suggest_deletions,
            delete_files,
            restore_files,
            reveal_in_folder,
            log_path,
        ])
        .run(tauri::generate_context!())
        .expect("error while running FileSieve");
}
