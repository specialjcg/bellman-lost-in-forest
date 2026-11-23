//! Tauri shell: replays the fit search for the Elm frontend.

mod commands;
pub mod lower_bound;
pub mod simulation;

/// Starts the application.
///
/// # Panics
/// When the Tauri window cannot start.
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            commands::forest_outline,
            commands::fit_search,
            commands::lower_bound_proof
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
