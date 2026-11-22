//! Thin Tauri wrappers over [`crate::cloud`].

use crate::cloud::{self, Sample};

#[tauri::command]
pub fn placement_cloud(
    waypoints: Option<Vec<[f64; 2]>>,
    positions: u32,
    angles: u32,
) -> Result<Vec<Sample>, String> {
    cloud::placement_cloud(waypoints.as_deref(), positions, angles)
        .map_err(|error| error.to_string())
}

#[tauri::command]
pub fn gibbs_tight(count: usize) -> Vec<Sample> {
    cloud::gibbs_tight(count)
}

#[tauri::command]
pub fn forest_outline() -> Vec<[f64; 2]> {
    cloud::forest_outline()
}

#[tauri::command]
pub fn escape_margin(
    waypoints: Option<Vec<[f64; 2]>>,
    x: f64,
    y: f64,
    theta: f64,
) -> Result<f64, String> {
    cloud::margin_at(waypoints.as_deref(), x, y, theta).map_err(|error| error.to_string())
}
