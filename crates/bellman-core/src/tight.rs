//! Placements where a known escape path barely escapes.
//!
//! An optimal path cannot escape every placement with room to spare, otherwise
//! shrinking it would still work. Its tight placements are therefore the ones a
//! lower bound must contain to approach its length.

use rayon::prelude::*;

use crate::escape::{Placement, escape_margin};
use crate::geometry::{Point, Triangle};
use crate::path::Polyline;

/// Initial pattern-search step, in length units and radians.
const INITIAL_STEP: f64 = 0.05;
const FINAL_STEP: f64 = 1e-10;
const MAX_MOVES: usize = 100_000;
/// Placements closer than this (position and angle) count as the same one.
const DISTINCT_DISTANCE: f64 = 1e-3;
/// Seeds refined per requested placement.
const SEEDS_PER_RESULT: usize = 20;

/// A placement and the path's escape margin there.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TightPlacement {
    pub placement: Placement,
    pub margin: f64,
}

/// Pattern search lowering the escape margin from `seed`, start kept strictly inside.
#[must_use]
pub fn tighten(path_vertices: &[Point], forest: &Triangle, seed: Placement) -> TightPlacement {
    tighten_trace(path_vertices, forest, seed)
        .pop()
        .expect("a trace always holds its seed")
}

/// Every placement [`tighten`] moves through, seed first: the margin
/// strictly decreases along the trace.
#[must_use]
pub fn tighten_trace(
    path_vertices: &[Point],
    forest: &Triangle,
    seed: Placement,
) -> Vec<TightPlacement> {
    let margin_at =
        |placement: Placement| escape_margin(path_vertices.iter().copied(), forest, placement);
    let mut trace = vec![TightPlacement {
        placement: seed,
        margin: margin_at(seed),
    }];
    let mut step = INITIAL_STEP;
    for _ in 0..MAX_MOVES {
        if step < FINAL_STEP {
            break;
        }
        let best = trace[trace.len() - 1];
        let improved = pattern_moves(best.placement, step)
            .filter(|candidate| forest.outside_excess(candidate.start) < 0.0)
            .map(|candidate| TightPlacement {
                placement: candidate,
                margin: margin_at(candidate),
            })
            .find(|candidate| candidate.margin < best.margin);
        match improved {
            Some(candidate) => trace.push(candidate),
            None => step /= 2.0,
        }
    }
    trace
}

/// The six axis moves of size `step` in `(x, y, rotation)`.
fn pattern_moves(placement: Placement, step: f64) -> impl Iterator<Item = Placement> {
    [
        (step, 0.0, 0.0),
        (-step, 0.0, 0.0),
        (0.0, step, 0.0),
        (0.0, -step, 0.0),
        (0.0, 0.0, step),
        (0.0, 0.0, -step),
    ]
    .into_iter()
    .map(move |(shift_x, shift_y, turn)| Placement {
        start: placement.start + Point::new(shift_x, shift_y),
        rotation: placement.rotation + turn,
    })
}

fn are_same(first: Placement, second: Placement) -> bool {
    let turn = (first.rotation - second.rotation).rem_euclid(std::f64::consts::TAU);
    let angle_gap = turn.min(std::f64::consts::TAU - turn);
    (first.start - second.start).norm() < DISTINCT_DISTANCE && angle_gap < DISTINCT_DISTANCE
}

/// Up to `count` distinct locally tightest placements, refined from the
/// tightest `seeds`.
#[must_use]
pub fn tight_placements(
    path: &Polyline,
    forest: &Triangle,
    seeds: &[Placement],
    count: usize,
) -> Vec<TightPlacement> {
    let margin_at =
        |placement: Placement| escape_margin(path.vertices().iter().copied(), forest, placement);
    let mut ranked: Vec<(Placement, f64)> = seeds
        .par_iter()
        .map(|seed| (*seed, margin_at(*seed)))
        .collect();
    ranked.sort_by(|left, right| left.1.total_cmp(&right.1));
    let refined: Vec<TightPlacement> = ranked
        .par_iter()
        .take(count.saturating_mul(SEEDS_PER_RESULT))
        .map(|(seed, _)| tighten(path.vertices(), forest, *seed))
        .collect();
    let mut distinct: Vec<TightPlacement> = Vec::with_capacity(count);
    let mut sorted = refined;
    sorted.sort_by(|left, right| left.margin.total_cmp(&right.margin));
    for candidate in sorted {
        if distinct.len() == count {
            break;
        }
        if !distinct
            .iter()
            .any(|kept| are_same(kept.placement, candidate.placement))
        {
            distinct.push(candidate);
        }
    }
    distinct
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::escape::placement_grid;

    fn margin_of(path: &Polyline, forest: &Triangle, placement: Placement) -> f64 {
        escape_margin(path.vertices().iter().copied(), forest, placement)
    }

    fn placement_at(x: f64, y: f64, rotation: f64) -> Placement {
        Placement {
            start: Point::new(x, y),
            rotation,
        }
    }

    #[test]
    fn placements_within_tolerance_are_the_same() {
        let reference = placement_at(0.1, 0.5, 1.0);

        let close = placement_at(0.1 + 1e-4, 0.5, 1.0 + 1e-4);

        assert!(are_same(reference, close));
    }

    #[test]
    fn rotations_wrapping_around_a_full_turn_are_the_same() {
        let reference = placement_at(0.1, 0.5, 1e-4);

        let wrapped = placement_at(0.1, 0.5, std::f64::consts::TAU - 1e-4);

        assert!(are_same(reference, wrapped));
    }

    #[test]
    fn shifted_start_is_a_different_placement() {
        let reference = placement_at(0.1, 0.5, 1.0);

        let shifted = placement_at(0.1, 0.5 + 0.01, 1.0);

        assert!(!are_same(reference, shifted));
    }

    #[test]
    fn turned_placement_is_a_different_placement() {
        let reference = placement_at(0.1, 0.5, 1.0);

        let turned = placement_at(0.1, 0.5, 1.01);

        assert!(!are_same(reference, turned));
    }

    #[test]
    fn pattern_moves_step_each_coordinate_both_ways() {
        let center = placement_at(1.0, 2.0, 3.0);

        let moves: Vec<(f64, f64, f64)> = pattern_moves(center, 0.5)
            .map(|moved| (moved.start.x, moved.start.y, moved.rotation))
            .collect();

        assert_eq!(
            moves,
            vec![
                (1.5, 2.0, 3.0),
                (0.5, 2.0, 3.0),
                (1.0, 2.5, 3.0),
                (1.0, 1.5, 3.0),
                (1.0, 2.0, 3.5),
                (1.0, 2.0, 2.5),
            ]
        );
    }

    #[test]
    fn tightening_never_loosens_and_stays_inside() {
        let forest = Triangle::gibbs_80_80_20();
        let path = Polyline::gibbs_conjecture();
        let seed = Placement {
            start: forest.incenter(),
            rotation: 0.7,
        };

        let tight = tighten(path.vertices(), &forest, seed);

        assert!(tight.margin <= margin_of(&path, &forest, seed));
        assert!(forest.outside_excess(tight.placement.start) < 0.0);
        assert_eq!(tight.margin, margin_of(&path, &forest, tight.placement));
    }

    #[test]
    fn trace_starts_at_seed_and_ends_at_tightened_placement() {
        let forest = Triangle::gibbs_80_80_20();
        let path = Polyline::gibbs_conjecture();
        let seed = placement_at(0.0, 0.8, 0.7);

        let trace = tighten_trace(path.vertices(), &forest, seed);

        assert_eq!(trace[0].placement, seed);
        assert_eq!(
            trace.last().copied(),
            Some(tighten(path.vertices(), &forest, seed))
        );
    }

    #[test]
    fn trace_margin_strictly_decreases() {
        let forest = Triangle::gibbs_80_80_20();
        let path = Polyline::gibbs_conjecture();

        let trace = tighten_trace(path.vertices(), &forest, placement_at(0.0, 0.8, 0.7));

        assert!(trace.len() > 1);
        assert!(trace.windows(2).all(|pair| pair[1].margin < pair[0].margin));
    }

    #[test]
    fn gibbs_path_is_tight_but_never_trapped() {
        let forest = Triangle::gibbs_80_80_20();
        let path = Polyline::gibbs_conjecture();
        let seeds = placement_grid(&forest, 12, 72);

        let tight = tight_placements(&path, &forest, &seeds, 8);

        assert!(tight.iter().all(|found| found.margin >= -1e-9));
        assert!(tight.iter().any(|found| found.margin < 1e-6));
    }

    #[test]
    fn shrunk_gibbs_path_is_trapped_at_a_tight_placement() {
        let forest = Triangle::gibbs_80_80_20();
        let path = Polyline::gibbs_conjecture();
        let shrunk_waypoints: Vec<Point> = path.vertices()[1..]
            .iter()
            .map(|vertex| vertex.scaled(0.99))
            .collect();
        let shrunk = Polyline::from_origin(&shrunk_waypoints).expect("valid path");
        let seeds = placement_grid(&forest, 12, 72);

        let tight = tight_placements(&path, &forest, &seeds, 8);

        assert!(
            tight
                .iter()
                .any(|found| margin_of(&shrunk, &forest, found.placement) < 0.0)
        );
    }

    #[test]
    fn tight_placements_are_distinct_and_at_most_count() {
        let forest = Triangle::gibbs_80_80_20();
        let path = Polyline::gibbs_conjecture();
        let seeds = placement_grid(&forest, 8, 36);

        let tight = tight_placements(&path, &forest, &seeds, 5);

        assert!(tight.len() <= 5 && !tight.is_empty());
        for (index, first) in tight.iter().enumerate() {
            for second in &tight[index + 1..] {
                assert!(!are_same(first.placement, second.placement));
            }
        }
    }

    #[test]
    fn tight_placements_are_sorted_tightest_first() {
        let forest = Triangle::gibbs_80_80_20();
        let path = Polyline::gibbs_conjecture();
        let seeds = placement_grid(&forest, 8, 36);

        let tight = tight_placements(&path, &forest, &seeds, 5);

        assert!(
            tight
                .windows(2)
                .all(|pair| pair[0].margin <= pair[1].margin)
        );
    }
}
