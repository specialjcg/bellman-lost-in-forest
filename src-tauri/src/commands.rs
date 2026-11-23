//! Thin Tauri wrappers over [`crate::simulation`] and [`crate::lower_bound`].

use crate::lower_bound::{self, ProofReplay};
use crate::simulation::{self, FitSearch};

#[tauri::command]
pub fn forest_outline() -> Vec<[f64; 2]> {
    simulation::forest_outline()
}

#[tauri::command]
pub fn fit_search(waypoints: Vec<[f64; 2]>) -> Result<FitSearch, String> {
    simulation::fit_search(&waypoints).map_err(|error| error.to_string())
}

/// Runs off the main thread: larger targets take seconds.
#[tauri::command]
pub async fn lower_bound_proof(target: f64) -> Result<ProofReplay, String> {
    tauri::async_runtime::spawn_blocking(move || lower_bound::proof_replay(target))
        .await
        .map_err(|error| error.to_string())?
        .map_err(|error| error.to_string())
}
