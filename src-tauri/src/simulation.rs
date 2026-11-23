//! Search for a placement where a path fits strictly inside the forest,
//! recorded frame by frame so the frontend can replay it.

use bellman_core::escape::{Placement, escape_margin, placement_grid};
use bellman_core::geometry::{Point, Triangle};
use bellman_core::path::{PathError, Polyline};
use bellman_core::tight::{TightPlacement, tighten_trace};
use rayon::prelude::*;
use serde::Serialize;
use thiserror::Error;

/// Placement grid scanned before refining.
const SCAN_POSITIONS: u32 = 24;
const SCAN_ANGLES: u32 = 240;
/// Tightest scanned placements refined by pattern search.
const REFINED_SEEDS: usize = 40;
/// Frames replayed for each phase.
const SCAN_FRAMES: usize = 60;
const REFINE_FRAMES: usize = 90;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Phase {
    /// Placements tried across the whole forest.
    Scan,
    /// The tightest one pushed deeper inside.
    Refine,
}

/// One placement shown during the replay and the path's escape margin there
/// (negative: the path fits inside, the hiker is trapped).
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Frame {
    pub x: f64,
    pub y: f64,
    pub theta: f64,
    pub margin: f64,
    pub phase: Phase,
}

/// Replay of the search and its verdict.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FitSearch {
    pub length: f64,
    pub frames: Vec<Frame>,
    /// Lowest margin found; negative means the path fits somewhere.
    pub best_margin: f64,
}

#[derive(Debug, Error, PartialEq)]
pub enum SimulationError {
    #[error("invalid path: {0}")]
    Path(#[from] PathError),
}

/// Scans the forest for the placement where the path is deepest inside,
/// then refines it.
///
/// # Errors
/// Fails on an invalid path.
pub fn fit_search(waypoints: &[[f64; 2]]) -> Result<FitSearch, SimulationError> {
    let points: Vec<Point> = waypoints.iter().map(|[x, y]| Point::new(*x, *y)).collect();
    let path = Polyline::from_origin(&points)?;
    let forest = Triangle::gibbs_80_80_20();
    let margin_at =
        |placement: Placement| escape_margin(path.vertices().iter().copied(), &forest, placement);
    let scanned: Vec<(Placement, f64)> = placement_grid(&forest, SCAN_POSITIONS, SCAN_ANGLES)
        .par_iter()
        .map(|placement| (*placement, margin_at(*placement)))
        .collect();
    let mut ranked = scanned.clone();
    ranked.sort_by(|left, right| left.1.total_cmp(&right.1));
    let best_trace = ranked
        .par_iter()
        .take(REFINED_SEEDS)
        .map(|(seed, _)| tighten_trace(path.vertices(), &forest, *seed))
        .min_by(|left, right| final_margin(left).total_cmp(&final_margin(right)))
        .unwrap_or_default();
    let scan_frames = evenly_spaced(&scanned, SCAN_FRAMES)
        .into_iter()
        .map(|(placement, margin)| frame(placement, margin, Phase::Scan));
    let refine_frames = evenly_spaced(&best_trace, REFINE_FRAMES)
        .into_iter()
        .map(|found| frame(found.placement, found.margin, Phase::Refine));
    Ok(FitSearch {
        length: path.length(),
        frames: scan_frames.chain(refine_frames).collect(),
        best_margin: final_margin(&best_trace),
    })
}

fn final_margin(trace: &[TightPlacement]) -> f64 {
    trace.last().map_or(f64::INFINITY, |found| found.margin)
}

fn frame(placement: Placement, margin: f64, phase: Phase) -> Frame {
    Frame {
        x: placement.start.x,
        y: placement.start.y,
        theta: placement.rotation.rem_euclid(std::f64::consts::TAU),
        margin,
        phase,
    }
}

/// At most `count` items spread evenly, first and last always kept.
fn evenly_spaced<T: Copy>(items: &[T], count: usize) -> Vec<T> {
    if items.len() <= count {
        return items.to_vec();
    }
    if count < 2 {
        return items.iter().copied().take(count).collect();
    }
    (0..count)
        .map(|index| items[index * (items.len() - 1) / (count - 1)])
        .collect()
}

/// Vertices of the 80-80-20 forest, counterclockwise.
#[must_use]
pub fn forest_outline() -> Vec<[f64; 2]> {
    Triangle::gibbs_80_80_20()
        .vertices()
        .iter()
        .map(|vertex| [vertex.x, vertex.y])
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const GIBBS: [[f64; 2]; 2] = [[1.0, 0.0], [0.5, 0.866_025_403_784_438_6]];

    #[test]
    fn gibbs_path_never_fits_inside() {
        let search = fit_search(&GIBBS).expect("valid path");

        assert!(search.best_margin >= -1e-9);
        assert!((search.length - 2.0).abs() < 1e-12);
    }

    #[test]
    fn shrunk_gibbs_path_fits_inside() {
        let shrunk = GIBBS.map(|[x, y]| [0.9 * x, 0.9 * y]);

        let search = fit_search(&shrunk).expect("valid path");

        assert!(search.best_margin < 0.0);
    }

    #[test]
    fn replay_scans_then_refines_down_to_the_best_margin() {
        let search = fit_search(&[[1.5, 0.0]]).expect("valid path");
        let scan_count = search
            .frames
            .iter()
            .take_while(|shown| shown.phase == Phase::Scan)
            .count();

        assert_eq!(scan_count, SCAN_FRAMES);
        assert!(
            search.frames[scan_count..]
                .iter()
                .all(|shown| shown.phase == Phase::Refine)
        );
        assert_eq!(
            search.frames.last().map(|shown| shown.margin),
            Some(search.best_margin)
        );
    }

    #[test]
    fn refine_margins_never_rise() {
        let search = fit_search(&[[1.5, 0.0]]).expect("valid path");
        let refine: Vec<f64> = search
            .frames
            .iter()
            .filter(|shown| shown.phase == Phase::Refine)
            .map(|shown| shown.margin)
            .collect();

        assert!(refine.windows(2).all(|pair| pair[1] <= pair[0]));
    }

    #[test]
    fn empty_path_is_rejected() {
        assert_eq!(
            fit_search(&[]),
            Err(SimulationError::Path(PathError::Empty))
        );
    }

    #[test]
    fn evenly_spaced_keeps_ends() {
        let items: Vec<u32> = (0..10).collect();

        assert_eq!(evenly_spaced(&items, 4), vec![0, 3, 6, 9]);
    }

    #[test]
    fn evenly_spaced_keeps_short_lists_whole() {
        assert_eq!(evenly_spaced(&[1, 2], 5), vec![1, 2]);
    }

    #[test]
    fn outline_has_unit_base_on_x_axis() {
        let outline = forest_outline();

        assert_eq!(outline.len(), 3);
        assert!((outline[1][0] - outline[0][0] - 1.0).abs() < 1e-12);
    }
}
