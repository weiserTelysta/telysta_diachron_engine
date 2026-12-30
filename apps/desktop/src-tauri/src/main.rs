#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use telysta_app::EngineInfo;

#[tauri::command]
fn engine_info() -> EngineInfo {
    telysta_app::engine_info()
}

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![engine_info])
        .run(tauri::generate_context!())
        .expect("error while running Telysta desktop application");
}
