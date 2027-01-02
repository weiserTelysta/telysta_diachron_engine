#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod window_state;

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};
use tauri::{LogicalPosition, LogicalSize, Manager, WindowEvent};
use telysta_app::{
    AdoptCandidateRequest, ApaSandboxReport, AppSession, AutoSeedReport, CandidateChainOverride,
    CandidateRuleOverride, CommitReceipt, CommitRequest, EngineInfo, OperationReceiptStatus,
    PreviewInflectionParadigmRequest, PreviewWordFormationRequest, ProjectEvolutionReport,
    ProjectSnapshot, ReferenceCatalog, ScratchpadInputMode, ScratchpadPreviewReport,
    UpdateBlockTextRequest, WatchedPassageEval,
};
use telysta_core::diagnostic::{Diagnostic, DiagnosticCode};
use telysta_core::entity::{ProjectSummary, PublishedEdition, WorkingDraft};
use telysta_core::id::{BlockId, EditionId, LexemeId, ProjectId, RevisionId, SenseId};
use telysta_core::morphology::{InflectionParadigmPreview, WordFormationPreview};
use telysta_core::phonology::{
    LexiconSearchMode, PhonologyProfile, RootGenerationReport, RootGenerationRequest,
};
use telysta_core::sound_change::StepResult;
use window_state::{
    compute_initial_window_bounds, is_valid_zoom_percent, load_persisted_window_state,
    save_persisted_window_state, LogicalWorkArea, PersistedWindowState, DEFAULT_HEIGHT,
    DEFAULT_WIDTH,
};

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
fn get_reference_catalog() -> ReferenceCatalog {
    telysta_app::reference_catalog()
}

#[tauri::command]
fn default_projects_dir(app: tauri::AppHandle) -> Result<String, Diagnostic> {
    let base = app
        .path()
        .document_dir()
        .or_else(|_| app.path().app_data_dir())
        .map_err(|e| {
            Diagnostic::error(DiagnosticCode::StorageIoError).with_param("detail", e.to_string())
        })?;
    Ok(base.join("Telysta").to_string_lossy().into_owned())
}

#[tauri::command]
fn create_project(
    state: tauri::State<'_, AppState>,
    path: String,
    name: String,
    default_lang: String,
) -> Result<ProjectSnapshot, Diagnostic> {
    let p = std::path::Path::new(&path);
    if let Some(parent) = p.parent() {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent).map_err(|e| {
                Diagnostic::error(DiagnosticCode::StorageIoError)
                    .with_param("detail", e.to_string())
            })?;
        }
    }
    lock_session(&state)?.create_project(path, name, default_lang)
}

#[tauri::command]
fn seed_apa_demo(
    state: tauri::State<'_, AppState>,
    ui_locale: String,
) -> Result<ProjectSnapshot, Diagnostic> {
    let demo_path =
        std::env::temp_dir().join(format!("telysta_apa_{}.telysta", ProjectId::generate()));
    lock_session(&state)?.seed_apa_demo(demo_path, &ui_locale)
}

#[tauri::command]
fn seed_long_reach_demo(
    state: tauri::State<'_, AppState>,
    ui_locale: String,
) -> Result<ProjectSnapshot, Diagnostic> {
    let demo_path = std::env::temp_dir().join(format!(
        "telysta_long_reach_{}.telysta",
        ProjectId::generate()
    ));
    lock_session(&state)?.seed_long_reach_demo(demo_path, &ui_locale)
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
    project_id: String,
    session_token: u64,
    client_seq: u64,
    key: String,
    content: String,
) -> Result<WorkingDraft, Diagnostic> {
    let expected_project = ProjectId::new(project_id).map_err(|detail| {
        Diagnostic::error(DiagnosticCode::InvalidInput).with_param("detail", detail)
    })?;
    lock_session(&state)?.save_draft_checked(
        &expected_project,
        session_token,
        client_seq,
        &key,
        &content,
    )
}

#[tauri::command]
fn commit_operation(
    state: tauri::State<'_, AppState>,
    req: CommitRequest,
) -> Result<CommitReceipt, Diagnostic> {
    telysta_app::validate_desktop_commit_mutations(&req.mutations)?;
    lock_session(&state)?.commit(req)
}

#[tauri::command]
fn commit_forge_root(
    state: tauri::State<'_, AppState>,
    req: CommitRequest,
) -> Result<CommitReceipt, Diagnostic> {
    lock_session(&state)?.commit_forge_root(req)
}

#[tauri::command]
fn check_commit_receipt(
    state: tauri::State<'_, AppState>,
    req: CommitRequest,
) -> Result<OperationReceiptStatus, Diagnostic> {
    lock_session(&state)?.check_commit_receipt(&req)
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

#[tauri::command]
fn split_block(
    state: tauri::State<'_, AppState>,
    block_id: String,
    split_char: usize,
) -> Result<ProjectSnapshot, Diagnostic> {
    let id = BlockId::new(block_id).map_err(|detail| {
        Diagnostic::error(DiagnosticCode::InvalidInput).with_param("detail", detail)
    })?;
    lock_session(&state)?.split_block(&id, split_char)
}

#[tauri::command]
fn duplicate_block(
    state: tauri::State<'_, AppState>,
    block_id: String,
) -> Result<ProjectSnapshot, Diagnostic> {
    let id = BlockId::new(block_id).map_err(|detail| {
        Diagnostic::error(DiagnosticCode::InvalidInput).with_param("detail", detail)
    })?;
    lock_session(&state)?.duplicate_block(&id)
}

#[tauri::command]
fn move_block(
    state: tauri::State<'_, AppState>,
    block_id: String,
    move_up: bool,
) -> Result<ProjectSnapshot, Diagnostic> {
    let id = BlockId::new(block_id).map_err(|detail| {
        Diagnostic::error(DiagnosticCode::InvalidInput).with_param("detail", detail)
    })?;
    lock_session(&state)?.move_block(&id, move_up)
}

#[tauri::command]
fn update_block_text(
    state: tauri::State<'_, AppState>,
    req: UpdateBlockTextRequest,
) -> Result<CommitReceipt, Diagnostic> {
    lock_session(&state)?.update_block_text_idempotent(req)
}

#[tauri::command]
fn check_update_block_receipt(
    state: tauri::State<'_, AppState>,
    req: UpdateBlockTextRequest,
) -> Result<OperationReceiptStatus, Diagnostic> {
    lock_session(&state)?.check_update_block_receipt(&req)
}

#[tauri::command]
fn retire_sense(
    state: tauri::State<'_, AppState>,
    sense_id: String,
) -> Result<ProjectSnapshot, Diagnostic> {
    let id = SenseId::new(sense_id).map_err(|detail| {
        Diagnostic::error(DiagnosticCode::InvalidInput).with_param("detail", detail)
    })?;
    lock_session(&state)?.retire_sense(&id)
}

#[tauri::command]
fn split_sense(
    state: tauri::State<'_, AppState>,
    sense_id: String,
    first_glosses: BTreeMap<String, String>,
    second_glosses: BTreeMap<String, String>,
) -> Result<ProjectSnapshot, Diagnostic> {
    let id = SenseId::new(sense_id).map_err(|detail| {
        Diagnostic::error(DiagnosticCode::InvalidInput).with_param("detail", detail)
    })?;
    lock_session(&state)?.split_sense(&id, first_glosses, second_glosses)
}

#[tauri::command]
fn merge_senses(
    state: tauri::State<'_, AppState>,
    source_sense_id: String,
    target_sense_id: String,
) -> Result<ProjectSnapshot, Diagnostic> {
    let src = SenseId::new(source_sense_id).map_err(|detail| {
        Diagnostic::error(DiagnosticCode::InvalidInput).with_param("detail", detail)
    })?;
    let dst = SenseId::new(target_sense_id).map_err(|detail| {
        Diagnostic::error(DiagnosticCode::InvalidInput).with_param("detail", detail)
    })?;
    lock_session(&state)?.merge_senses(&src, &dst)
}

#[tauri::command]
fn start_temp_candidate(
    state: tauri::State<'_, AppState>,
    label: String,
    rule_source: String,
    vowels: Vec<String>,
    paused: bool,
) -> Result<ProjectSnapshot, Diagnostic> {
    lock_session(&state)?.start_temp_candidate(label, rule_source, vowels, paused)
}

#[tauri::command]
fn discard_temp_candidate(
    state: tauri::State<'_, AppState>,
) -> Result<ProjectSnapshot, Diagnostic> {
    lock_session(&state)?.discard_temp_candidate()
}

#[tauri::command]
fn adopt_temp_candidate(
    state: tauri::State<'_, AppState>,
    req: AdoptCandidateRequest,
) -> Result<CommitReceipt, Diagnostic> {
    lock_session(&state)?.adopt_temp_candidate(req)
}

#[tauri::command]
fn evaluate_watched_passages(
    state: tauri::State<'_, AppState>,
) -> Result<Vec<WatchedPassageEval>, Diagnostic> {
    lock_session(&state)?.evaluate_watched_passages()
}

#[tauri::command]
fn evaluate_project_evolution(
    state: tauri::State<'_, AppState>,
    candidate_override: Option<CandidateRuleOverride>,
) -> Result<ProjectEvolutionReport, Diagnostic> {
    lock_session(&state)?.evaluate_project_evolution(candidate_override.as_ref())
}

#[tauri::command]
fn evaluate_project_chain_evolution(
    state: tauri::State<'_, AppState>,
    candidate_chain: Option<CandidateChainOverride>,
) -> Result<ProjectEvolutionReport, Diagnostic> {
    lock_session(&state)?.evaluate_project_chain_evolution(candidate_chain.as_ref())
}

#[tauri::command]
fn preview_scratchpad_word(
    state: tauri::State<'_, AppState>,
    input: String,
    mode: ScratchpadInputMode,
) -> Result<ScratchpadPreviewReport, Diagnostic> {
    lock_session(&state)?.preview_scratchpad_word(&input, mode)
}

#[tauri::command]
fn update_phonology(
    state: tauri::State<'_, AppState>,
    profile: PhonologyProfile,
) -> Result<ProjectSnapshot, Diagnostic> {
    lock_session(&state)?.update_phonology(profile)
}

#[tauri::command]
fn generate_root_candidates(
    state: tauri::State<'_, AppState>,
    req: RootGenerationRequest,
) -> Result<RootGenerationReport, Diagnostic> {
    lock_session(&state)?.generate_root_candidates(&req)
}

#[tauri::command]
fn auto_seed_core_lexicon(
    state: tauri::State<'_, AppState>,
    seed: u64,
    count: usize,
    min_syllables: usize,
    max_syllables: usize,
) -> Result<ProjectSnapshot, Diagnostic> {
    lock_session(&state)?.auto_seed_core_lexicon(seed, count, min_syllables, max_syllables)
}

#[tauri::command]
fn auto_seed_core_lexicon_detailed(
    state: tauri::State<'_, AppState>,
    seed: u64,
    count: usize,
    min_syllables: usize,
    max_syllables: usize,
) -> Result<AutoSeedReport, Diagnostic> {
    lock_session(&state)?.auto_seed_core_lexicon_detailed(seed, count, min_syllables, max_syllables)
}

#[tauri::command]
fn search_lexicon(
    state: tauri::State<'_, AppState>,
    mode: LexiconSearchMode,
    query: String,
) -> Result<Vec<LexemeId>, Diagnostic> {
    lock_session(&state)?.search_lexicon(mode, &query)
}

#[tauri::command]
fn guess_ipa_from_spelling(
    state: tauri::State<'_, AppState>,
    spelling: String,
) -> Result<Vec<String>, Diagnostic> {
    lock_session(&state)?.guess_ipa_from_spelling(&spelling)
}

#[tauri::command]
fn preview_word_formation(
    state: tauri::State<'_, AppState>,
    req: PreviewWordFormationRequest,
) -> Result<WordFormationPreview, Diagnostic> {
    lock_session(&state)?.preview_word_formation(&req)
}

#[tauri::command]
fn preview_inflection_paradigm(
    state: tauri::State<'_, AppState>,
    req: PreviewInflectionParadigmRequest,
) -> Result<InflectionParadigmPreview, Diagnostic> {
    lock_session(&state)?.preview_inflection_paradigm(&req)
}

#[tauri::command]
fn preview_linked_changes(
    req: telysta_core::linked::Trial,
) -> Result<Vec<telysta_core::linked::Trace>, Diagnostic> {
    telysta_core::linked::preview(&req)
}

#[tauri::command]
fn preview_sound_change_rule(
    rule_source: String,
    vowels: Vec<String>,
    sample_inputs: Vec<Vec<String>>,
) -> Result<Vec<StepResult>, Diagnostic> {
    telysta_app::preview_sound_change_rule(&rule_source, &vowels, &sample_inputs)
}

#[tauri::command]
fn evaluate_apa_sandbox(
    rule_source: String,
    vowels: Vec<String>,
    pause_in_temp_b: bool,
    extra_pron_canon: bool,
) -> Result<ApaSandboxReport, Diagnostic> {
    telysta_app::evaluate_apa_sandbox(&rule_source, &vowels, pause_in_temp_b, extra_pron_canon)
}

#[tauri::command]
fn set_ui_zoom(window: tauri::WebviewWindow, zoom_percent: u16) -> Result<(), Diagnostic> {
    if !is_valid_zoom_percent(zoom_percent) {
        return Err(
            Diagnostic::error(DiagnosticCode::InvalidInput).with_param("detail", "invalid_zoom")
        );
    }
    window
        .set_zoom(f64::from(zoom_percent) / 100.0)
        .map_err(|_| Diagnostic::error(DiagnosticCode::StorageIoError))
}

fn current_logical_work_area(window: &tauri::WebviewWindow) -> Option<LogicalWorkArea> {
    let monitor = window
        .current_monitor()
        .ok()
        .flatten()
        .or_else(|| window.primary_monitor().ok().flatten())?;
    let scale = monitor.scale_factor().max(0.5);
    let wa = monitor.work_area();
    Some(LogicalWorkArea {
        x: (f64::from(wa.position.x) / scale).round() as i32,
        y: (f64::from(wa.position.y) / scale).round() as i32,
        width: (f64::from(wa.size.width) / scale).floor().max(1.0) as u32,
        height: (f64::from(wa.size.height) / scale).floor().max(1.0) as u32,
    })
}

fn capture_unmaximized_geometry(
    window: &tauri::WebviewWindow,
    slot: &Arc<Mutex<PersistedWindowState>>,
) {
    if window.is_maximized().unwrap_or(false) || window.is_minimized().unwrap_or(false) {
        return;
    }
    let scale = window.scale_factor().unwrap_or(1.0).max(0.5);
    let Ok(size) = window.inner_size() else {
        return;
    };
    let width = (f64::from(size.width) / scale).round() as u32;
    let height = (f64::from(size.height) / scale).round() as u32;
    if width < 320 || height < 240 {
        return;
    }
    let pos = window.outer_position().ok().map(|p| {
        (
            (f64::from(p.x) / scale).round() as i32,
            (f64::from(p.y) / scale).round() as i32,
        )
    });
    if let Ok(mut guard) = slot.lock() {
        guard.width = width;
        guard.height = height;
        if let Some((x, y)) = pos {
            guard.x = Some(x);
            guard.y = Some(y);
        }
    }
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(AppState(Mutex::new(AppSession::default())))
        .setup(|app| {
            let state_path = app
                .path()
                .app_config_dir()
                .ok()
                .map(|dir| dir.join("window-state.json"));
            if let Some(window) = app.get_webview_window("main") {
                let saved = state_path.as_deref().and_then(load_persisted_window_state);
                let initial_state = if let Some(wa) = current_logical_work_area(&window) {
                    let bounds = compute_initial_window_bounds(saved.as_ref(), wa);
                    let _ = window.set_size(LogicalSize::new(
                        f64::from(bounds.width),
                        f64::from(bounds.height),
                    ));
                    let _ = window.set_position(LogicalPosition::new(
                        f64::from(bounds.x),
                        f64::from(bounds.y),
                    ));
                    if bounds.maximized {
                        let _ = window.maximize();
                    }
                    PersistedWindowState {
                        width: bounds.width,
                        height: bounds.height,
                        x: Some(bounds.x),
                        y: Some(bounds.y),
                        maximized: bounds.maximized,
                    }
                } else {
                    saved.unwrap_or(PersistedWindowState {
                        width: DEFAULT_WIDTH,
                        height: DEFAULT_HEIGHT,
                        x: None,
                        y: None,
                        maximized: false,
                    })
                };

                let tracked = Arc::new(Mutex::new(initial_state));
                let win_handle = window.clone();
                let tracked_ev = Arc::clone(&tracked);
                window.on_window_event(move |event| match event {
                    WindowEvent::Resized(_) | WindowEvent::Moved(_) => {
                        capture_unmaximized_geometry(&win_handle, &tracked_ev);
                    }
                    WindowEvent::CloseRequested { .. } => {
                        capture_unmaximized_geometry(&win_handle, &tracked_ev);
                        if let Ok(mut guard) = tracked_ev.lock() {
                            guard.maximized = win_handle.is_maximized().unwrap_or(false);
                            if let Some(ref p) = state_path {
                                save_persisted_window_state(p, &guard);
                            }
                        }
                    }
                    _ => {}
                });
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            engine_info,
            get_reference_catalog,
            default_projects_dir,
            create_project,
            seed_apa_demo,
            seed_long_reach_demo,
            open_project,
            get_snapshot,
            save_draft,
            commit_operation,
            commit_forge_root,
            check_commit_receipt,
            undo_formal,
            redo_formal,
            publish_edition,
            export_backup,
            close_project,
            split_block,
            duplicate_block,
            move_block,
            update_block_text,
            check_update_block_receipt,
            retire_sense,
            split_sense,
            merge_senses,
            start_temp_candidate,
            discard_temp_candidate,
            adopt_temp_candidate,
            evaluate_watched_passages,
            evaluate_project_evolution,
            evaluate_project_chain_evolution,
            preview_scratchpad_word,
            update_phonology,
            generate_root_candidates,
            auto_seed_core_lexicon,
            auto_seed_core_lexicon_detailed,
            search_lexicon,
            guess_ipa_from_spelling,
            preview_word_formation,
            preview_inflection_paradigm,
            preview_linked_changes,
            preview_sound_change_rule,
            evaluate_apa_sandbox,
            set_ui_zoom
        ])
        .run(tauri::generate_context!())
        .expect("error while running Telysta desktop application");
}
