//! Tauri shell: exposes the placement space to the Elm frontend.

pub mod cloud;
mod commands;

/// Starts the application.
///
/// # Panics
/// When the Tauri window cannot start.
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            commands::placement_cloud,
            commands::gibbs_tight,
            commands::forest_outline,
            commands::escape_margin,
            commands::judge_path
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
