#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::sync::Mutex;
use telysta_app::{AppSession, CommitReceipt, CommitRequest, EngineInfo, ProjectSnapshot};
use telysta_core::diagnostic::{Diagnostic, DiagnosticCode};
use telysta_core::entity::{ProjectSummary, PublishedEdition, WorkingDraft};
use telysta_core::id::{EditionId, RevisionId};

struct AppState(Mutex<AppSession>);

fn lock_session<'a>(
    state: &'a tauri::State<'_, AppState>,
) -> Result<std::sync::MutexGuard<'a, AppSession>, Diagnostic> {
    state
        .0
        .lock()
        .map_err(|_| Diagnostic::error(DiagnosticCode::StorageIoError))
}

#[tauri::command]
fn engine_info() -> EngineInfo {
    telysta_app::engine_info()
}

#[tauri::command]
fn create_project(
    state: tauri::State<'_, AppState>,
    path: String,
    name: String,
    default_lang: String,
) -> Result<ProjectSnapshot, Diagnostic> {
    lock_session(&state)?.create_project(path, name, default_lang)
}

#[tauri::command]
fn open_project(
    state: tauri::State<'_, AppState>,
    path: String,
) -> Result<ProjectSnapshot, Diagnostic> {
    lock_session(&state)?.open_project(path)
}

#[tauri::command]
fn get_snapshot(state: tauri::State<'_, AppState>) -> Result<ProjectSnapshot, Diagnostic> {
    lock_session(&state)?.snapshot()
}

#[tauri::command]
fn save_draft(
    state: tauri::State<'_, AppState>,
    key: String,
    content: String,
) -> Result<WorkingDraft, Diagnostic> {
    lock_session(&state)?.save_draft(&key, &content)
}

#[tauri::command]
fn commit_operation(
    state: tauri::State<'_, AppState>,
    req: CommitRequest,
) -> Result<CommitReceipt, Diagnostic> {
    lock_session(&state)?.commit(req)
}

#[tauri::command]
fn undo_formal(state: tauri::State<'_, AppState>) -> Result<RevisionId, Diagnostic> {
    lock_session(&state)?.undo()
}

#[tauri::command]
fn redo_formal(state: tauri::State<'_, AppState>) -> Result<RevisionId, Diagnostic> {
    lock_session(&state)?.redo()
}

#[tauri::command]
fn publish_edition(
    state: tauri::State<'_, AppState>,
    edition_id: String,
    label: String,
) -> Result<PublishedEdition, Diagnostic> {
    let id = EditionId::new(edition_id).map_err(|detail| {
        Diagnostic::error(DiagnosticCode::InvalidInput).with_param("detail", detail)
    })?;
    lock_session(&state)?.publish_edition(id, label)
}

#[tauri::command]
fn export_backup(
    state: tauri::State<'_, AppState>,
    dest: String,
) -> Result<ProjectSummary, Diagnostic> {
    lock_session(&state)?.export_backup(dest)
}

#[tauri::command]
fn close_project(state: tauri::State<'_, AppState>) -> Result<(), Diagnostic> {
    lock_session(&state)?.close_project()
}

fn main() {
    tauri::Builder::default()
        .manage(AppState(Mutex::new(AppSession::default())))
        .invoke_handler(tauri::generate_handler![
            engine_info,
            create_project,
            open_project,
            get_snapshot,
            save_draft,
            commit_operation,
            undo_formal,
            redo_formal,
            publish_edition,
            export_backup,
            close_project
        ])
        .run(tauri::generate_context!())
        .expect("error while running Telysta desktop application");
}
