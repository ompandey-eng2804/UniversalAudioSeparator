pub mod audio;
pub mod commands;
pub mod dsp;

use std::sync::Mutex;
use commands::ProcessedState;


#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .manage(ProcessedState(Mutex::new(None)))
        .invoke_handler(tauri::generate_handler![
            commands::load_audio,
            commands::process_separation,
            commands::save_audio,
            commands::preview_audio,
            commands::stop_preview
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
