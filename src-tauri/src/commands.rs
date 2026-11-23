//! Thin Tauri wrappers over [`crate::simulation`].

use crate::simulation::{self, FitSearch};

#[tauri::command]
pub fn forest_outline() -> Vec<[f64; 2]> {
    simulation::forest_outline()
}

#[tauri::command]
pub fn fit_search(waypoints: Vec<[f64; 2]>) -> Result<FitSearch, String> {
    simulation::fit_search(&waypoints).map_err(|error| error.to_string())
}
