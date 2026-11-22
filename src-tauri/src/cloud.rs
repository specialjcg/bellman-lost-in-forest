//! Samples of the placement space `(x, y, θ)` and the escape margin there.

use bellman_core::escape::{Placement, escape_margin, placement_grid};
use bellman_core::geometry::{Point, Triangle};
use bellman_core::path::{PathError, Polyline};
use bellman_core::tight::tight_placements;
use rayon::prelude::*;
use serde::Serialize;
use thiserror::Error;

/// Finest grid served, about 1800 starts × 720 angles: beyond, the webview chokes.
pub const MAX_POSITIONS: u32 = 60;
pub const MAX_ANGLES: u32 = 720;
pub const MAX_TIGHT: usize = 100;
/// Seed grid of the tight-placement search.
const TIGHT_SEED_POSITIONS: u32 = 24;
const TIGHT_SEED_ANGLES: u32 = 360;

/// Grid used to judge a player's path: fine enough to catch most failures,
/// fast enough to answer at once.
pub const JUDGE_POSITIONS: u32 = 24;
pub const JUDGE_ANGLES: u32 = 240;

/// Verdict on a path over the judging grid.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Judgement {
    pub length: f64,
    pub trapped_count: usize,
    pub placement_count: usize,
    /// Placement where the path stays deepest inside, when it is trapped somewhere.
    pub worst: Option<Sample>,
}

/// One placement and the path's escape margin there (negative: trapped).
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Sample {
    pub x: f64,
    pub y: f64,
    /// Rotation in `[0, 2π)`.
    pub theta: f64,
    pub margin: f64,
}

#[derive(Debug, Error, PartialEq)]
pub enum CloudError {
    #[error("grid {positions}×{angles} exceeds {MAX_POSITIONS}×{MAX_ANGLES}")]
    GridTooFine { positions: u32, angles: u32 },
    #[error("invalid path: {0}")]
    Path(#[from] PathError),
}

/// Escape margin of the path through `waypoints` (Gibbs' path when `None`)
/// on a placement grid.
///
/// # Errors
/// Fails on a grid finer than the limits or an invalid path.
pub fn placement_cloud(
    waypoints: Option<&[[f64; 2]]>,
    positions: u32,
    angles: u32,
) -> Result<Vec<Sample>, CloudError> {
    if positions > MAX_POSITIONS || angles > MAX_ANGLES {
        return Err(CloudError::GridTooFine { positions, angles });
    }
    let path = path_from(waypoints)?;
    let forest = Triangle::gibbs_80_80_20();
    Ok(placement_grid(&forest, positions, angles)
        .par_iter()
        .map(|placement| {
            sample(
                *placement,
                escape_margin(path.vertices().iter().copied(), &forest, *placement),
            )
        })
        .collect())
}

/// Judges the path on the judging grid.
///
/// # Errors
/// Fails on an invalid path.
pub fn judge_path(waypoints: Option<&[[f64; 2]]>) -> Result<Judgement, CloudError> {
    let length = path_from(waypoints)?.length();
    let cloud = placement_cloud(waypoints, JUDGE_POSITIONS, JUDGE_ANGLES)?;
    let trapped: Vec<&Sample> = cloud.iter().filter(|sample| sample.margin < 0.0).collect();
    Ok(Judgement {
        length,
        trapped_count: trapped.len(),
        placement_count: cloud.len(),
        worst: trapped
            .into_iter()
            .min_by(|left, right| left.margin.total_cmp(&right.margin))
            .copied(),
    })
}

/// Escape margin of the path for the single placement `(x, y, theta)`.
///
/// # Errors
/// Fails on an invalid path.
pub fn margin_at(
    waypoints: Option<&[[f64; 2]]>,
    x: f64,
    y: f64,
    theta: f64,
) -> Result<f64, CloudError> {
    let path = path_from(waypoints)?;
    let placement = Placement {
        start: Point::new(x, y),
        rotation: theta,
    };
    Ok(escape_margin(
        path.vertices().iter().copied(),
        &Triangle::gibbs_80_80_20(),
        placement,
    ))
}

fn path_from(waypoints: Option<&[[f64; 2]]>) -> Result<Polyline, CloudError> {
    Ok(match waypoints {
        Some(pairs) => {
            let points: Vec<Point> = pairs.iter().map(|[x, y]| Point::new(*x, *y)).collect();
            Polyline::from_origin(&points)?
        }
        None => Polyline::gibbs_conjecture(),
    })
}

fn sample(placement: Placement, margin: f64) -> Sample {
    Sample {
        x: placement.start.x,
        y: placement.start.y,
        theta: placement.rotation.rem_euclid(std::f64::consts::TAU),
        margin,
    }
}

/// Placements where Gibbs' path barely escapes, tightest first.
#[must_use]
pub fn gibbs_tight(count: usize) -> Vec<Sample> {
    let forest = Triangle::gibbs_80_80_20();
    let seeds = placement_grid(&forest, TIGHT_SEED_POSITIONS, TIGHT_SEED_ANGLES);
    tight_placements(
        &Polyline::gibbs_conjecture(),
        &forest,
        &seeds,
        count.min(MAX_TIGHT),
    )
    .into_iter()
    .map(|found| sample(found.placement, found.margin))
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

    #[test]
    fn cloud_has_one_sample_per_grid_placement() {
        let samples = placement_cloud(None, 4, 10).expect("valid grid");

        assert_eq!(samples.len(), 3 * 10);
    }

    #[test]
    fn gibbs_path_is_never_trapped_on_the_cloud() {
        let samples = placement_cloud(None, 12, 72).expect("valid grid");

        assert!(samples.iter().all(|sample| sample.margin >= -1e-9));
    }

    #[test]
    fn short_custom_path_is_trapped_somewhere() {
        let samples = placement_cloud(Some(&[[0.5, 0.0]]), 12, 72).expect("valid grid");

        assert!(samples.iter().any(|sample| sample.margin < 0.0));
    }

    #[test]
    fn rotations_stay_within_one_turn() {
        let samples = placement_cloud(None, 4, 10).expect("valid grid");

        assert!(
            samples
                .iter()
                .all(|sample| (0.0..std::f64::consts::TAU).contains(&sample.theta))
        );
    }

    #[test]
    fn too_fine_grid_is_rejected() {
        let result = placement_cloud(None, MAX_POSITIONS + 1, 10);

        assert_eq!(
            result,
            Err(CloudError::GridTooFine {
                positions: MAX_POSITIONS + 1,
                angles: 10
            })
        );
    }

    #[test]
    fn empty_custom_path_is_rejected() {
        let result = placement_cloud(Some(&[]), 4, 10);

        assert_eq!(result, Err(CloudError::Path(PathError::Empty)));
    }

    #[test]
    fn tight_placements_are_capped_and_wrapped() {
        let samples = gibbs_tight(MAX_TIGHT + 50);

        assert!(samples.len() <= MAX_TIGHT);
        assert!(
            samples
                .iter()
                .all(|sample| (0.0..std::f64::consts::TAU).contains(&sample.theta))
        );
    }

    #[test]
    fn gibbs_path_escapes_from_the_incenter() {
        let incenter = Triangle::gibbs_80_80_20().incenter();

        let margin = margin_at(None, incenter.x, incenter.y, 0.0).expect("valid path");

        assert!(margin >= 0.0);
    }

    #[test]
    fn tiny_path_is_trapped_at_the_incenter_by_its_depth() {
        let forest = Triangle::gibbs_80_80_20();
        let incenter = forest.incenter();

        let margin =
            margin_at(Some(&[[0.01, 0.0]]), incenter.x, incenter.y, 0.0).expect("valid path");

        assert!((margin + forest.inradius() - 0.01).abs() < 0.01);
        assert!(margin < 0.0);
    }

    #[test]
    fn gibbs_path_wins_with_length_two() {
        let judgement = judge_path(None).expect("valid path");

        assert!((judgement.length - 2.0).abs() < 1e-12);
        assert_eq!(judgement.trapped_count, 0);
        assert_eq!(judgement.worst, None);
    }

    #[test]
    fn straight_path_loses_at_its_deepest_trap() {
        let judgement = judge_path(Some(&[[1.5, 0.0]])).expect("valid path");
        let cloud = placement_cloud(Some(&[[1.5, 0.0]]), JUDGE_POSITIONS, JUDGE_ANGLES)
            .expect("valid grid");
        let deepest = cloud
            .iter()
            .map(|sample| sample.margin)
            .fold(f64::INFINITY, f64::min);

        assert!(judgement.trapped_count > 0);
        assert_eq!(judgement.placement_count, cloud.len());
        assert_eq!(judgement.worst.map(|worst| worst.margin), Some(deepest));
    }

    #[test]
    fn outline_has_unit_base_on_x_axis() {
        let outline = forest_outline();

        assert_eq!(outline.len(), 3);
        assert!((outline[1][0] - outline[0][0] - 1.0).abs() < 1e-12);
        assert_eq!(outline[0][1], 0.0);
    }
}
