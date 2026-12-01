//! Exact worst case of a path over every placement in a convex forest.
//!
//! For a fixed rotation, the translations that keep the whole path inside the
//! triangle form a homothet of the triangle, whose inradius is the deepest the
//! path can stay. Summing the three edge constraints weighted by the side
//! lengths (whose weighted outward normals cancel) gives that inradius in closed
//! form from the support function of the path. Only the rotation is left.
//! Between the angles where a support vertex changes, the weighted support sum
//! is a pure sinusoid `f` with `f'' = -f`, and `f ≥ 0` by subadditivity of the
//! support function since the weighted normals cancel: the margin is concave
//! there, so its minima lie at those angles.

use std::f64::consts::{PI, TAU};

use crate::geometry::{Point, Triangle};
use crate::path::Polyline;

/// Worst placement of a path: the rotation and the escape margin there.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WorstCase {
    /// Rotation of the path frame, radians in `[0, 2π)`.
    pub rotation: f64,
    /// Non-negative when the path escapes from every placement; otherwise
    /// minus the depth at which the path can be kept entirely inside.
    pub margin: f64,
}

/// Side length, unit outward normal and offset `normal·point_on_line` per edge.
pub(crate) struct Edge {
    pub(crate) length: f64,
    pub(crate) normal: Point,
    pub(crate) offset: f64,
}

pub(crate) fn edges(forest: &Triangle) -> Vec<Edge> {
    forest
        .side_lengths()
        .into_iter()
        .zip(forest.outward_edge_lines())
        .map(|(length, (normal, point_on_line))| Edge {
            length,
            normal,
            offset: normal.dot(point_on_line),
        })
        .collect()
}

/// Margin of the path rotated by `rotation`, at its best translation.
fn margin_at(vertices: &[Point], edges: &[Edge], rotation: f64) -> f64 {
    let perimeter: f64 = edges.iter().map(|edge| edge.length).sum();
    (weighted_support(vertices, edges, rotation) - weighted_offset(edges)) / perimeter
}

/// `Σ ℓ_e h(R₋θ n_e)`: the path escapes every translation at `rotation` when
/// it reaches the weighted offset, twice the area of the forest.
pub(crate) fn weighted_support(vertices: &[Point], edges: &[Edge], rotation: f64) -> f64 {
    edges
        .iter()
        .map(|edge| {
            let support = vertices
                .iter()
                .map(|vertex| vertex.rotated(rotation).dot(edge.normal))
                .fold(f64::NEG_INFINITY, f64::max);
            edge.length * support
        })
        .sum()
}

pub(crate) fn weighted_offset(edges: &[Edge]) -> f64 {
    edges.iter().map(|edge| edge.length * edge.offset).sum()
}

/// Smallest factor by which `path` must be scaled to escape every placement:
/// the weighted support sum scales with the path, so the factor is the
/// weighted offset over its minimum, found at the breakpoints.
#[must_use]
pub fn escape_scale(path: &Polyline, forest: &Triangle) -> f64 {
    let vertices = path.vertices();
    let edges = edges(forest);
    let smallest_support = breakpoints(vertices, &edges)
        .into_iter()
        .map(|rotation| weighted_support(vertices, &edges, rotation))
        .fold(f64::INFINITY, f64::min);
    weighted_offset(&edges) / smallest_support
}

fn normalized(angle: f64) -> f64 {
    angle.rem_euclid(TAU)
}

/// Rotations where the support vertex of some edge normal may change: the
/// rotated difference of two vertices is orthogonal to that normal.
fn breakpoints(vertices: &[Point], edges: &[Edge]) -> Vec<f64> {
    let mut angles = vec![0.0, TAU];
    for (index, first) in vertices.iter().enumerate() {
        for second in &vertices[index + 1..] {
            let difference = *second - *first;
            if difference.norm() == 0.0 {
                continue;
            }
            let difference_angle = difference.y.atan2(difference.x);
            for edge in edges {
                let normal_angle = edge.normal.y.atan2(edge.normal.x);
                let orthogonal = normal_angle - difference_angle + PI / 2.0;
                angles.push(normalized(orthogonal));
                angles.push(normalized(orthogonal + PI));
            }
        }
    }
    angles.sort_by(f64::total_cmp);
    angles
}

/// Exact worst placement of `path` in `forest`, over all rotations and all
/// translations.
///
/// A positive margin is a lower bound on the true one (starts outside the
/// forest are allowed); a non-positive margin is exact.
#[must_use]
pub fn worst_case(path: &Polyline, forest: &Triangle) -> WorstCase {
    candidate_cases(path, forest)
        .into_iter()
        .min_by(|left, right| left.margin.total_cmp(&right.margin))
        .unwrap_or(WorstCase {
            rotation: 0.0,
            margin: f64::INFINITY,
        })
}

/// Margin of `path` rotated by `rotation`, at its best translation.
#[must_use]
pub fn margin_at_rotation(path: &Polyline, forest: &Triangle, rotation: f64) -> f64 {
    margin_at(path.vertices(), &edges(forest), rotation)
}

/// Margin at every breakpoint: the local minima over rotations are among these.
fn candidate_cases(path: &Polyline, forest: &Triangle) -> Vec<WorstCase> {
    let vertices = path.vertices();
    let edges = edges(forest);
    breakpoints(vertices, &edges)
        .into_iter()
        .map(|rotation| WorstCase {
            rotation,
            margin: margin_at(vertices, &edges, rotation),
        })
        .collect()
}

/// Up to `count` most trapping rotations, pairwise at least `separation` apart,
/// most trapped first.
#[must_use]
pub fn trapping_rotations(
    path: &Polyline,
    forest: &Triangle,
    count: usize,
    separation: f64,
) -> Vec<WorstCase> {
    let mut candidates = candidate_cases(path, forest);
    candidates.sort_by(|left, right| left.margin.total_cmp(&right.margin));
    let mut selected: Vec<WorstCase> = Vec::with_capacity(count);
    for candidate in candidates {
        if selected.len() == count {
            break;
        }
        let far_from_selected = selected.iter().all(|chosen| {
            let difference = (chosen.rotation - candidate.rotation).rem_euclid(TAU);
            difference.min(TAU - difference) >= separation
        });
        if far_from_selected {
            selected.push(candidate);
        }
    }
    selected
}

/// Rotations where `path` escapes with margin at most `tolerance`, at least
/// `separation` apart, tightest first: an optimal path escapes no rotation with
/// room to spare, so these are the rotations a lower bound must contain.
#[must_use]
pub fn tight_rotations(
    path: &Polyline,
    forest: &Triangle,
    tolerance: f64,
    separation: f64,
) -> Vec<f64> {
    let count = candidate_cases(path, forest).len();
    trapping_rotations(path, forest, count, separation)
        .into_iter()
        .take_while(|case| case.margin <= tolerance)
        .map(|case| case.rotation)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::escape::{escape_margin, placement_grid};

    fn path(waypoints: &[(f64, f64)]) -> Polyline {
        let points: Vec<Point> = waypoints.iter().map(|&(x, y)| Point::new(x, y)).collect();
        Polyline::from_origin(&points).expect("test waypoints are valid")
    }

    #[test]
    fn unit_segment_is_trapped() {
        let segment = path(&[(1.0, 0.0)]);

        let worst = worst_case(&segment, &Triangle::gibbs_80_80_20());

        assert!(worst.margin < -0.1);
    }

    #[test]
    fn segment_longer_than_every_side_escapes() {
        let segment = path(&[(3.0, 0.0)]);

        let worst = worst_case(&segment, &Triangle::gibbs_80_80_20());

        assert!(worst.margin > 0.0);
    }

    #[test]
    fn gibbs_path_is_tight() {
        let worst = worst_case(&Polyline::gibbs_conjecture(), &Triangle::gibbs_80_80_20());

        assert!(worst.margin.abs() < 1e-9, "margin {}", worst.margin);
    }

    #[test]
    fn never_exceeds_the_margin_of_any_grid_placement() {
        let forest = Triangle::gibbs_80_80_20();
        let candidate = path(&[(0.7, 0.1), (0.9, 0.8), (0.2, 1.1)]);

        let worst = worst_case(&candidate, &forest);

        let grid_minimum = placement_grid(&forest, 30, 360)
            .into_iter()
            .map(|placement| {
                escape_margin(candidate.vertices().iter().copied(), &forest, placement)
            })
            .fold(f64::INFINITY, f64::min);
        assert!(worst.margin <= grid_minimum + 1e-12);
    }

    #[test]
    fn is_reached_by_the_returned_rotation_within_grid_resolution() {
        let forest = Triangle::gibbs_80_80_20();
        let candidate = path(&[(0.7, 0.1), (0.9, 0.8), (0.2, 1.1)]);

        let worst = worst_case(&candidate, &forest);

        let grid_minimum = placement_grid(&forest, 200, 1)
            .into_iter()
            .map(|placement| {
                let rotated = crate::escape::Placement {
                    rotation: worst.rotation,
                    ..placement
                };
                escape_margin(candidate.vertices().iter().copied(), &forest, rotated)
            })
            .fold(f64::INFINITY, f64::min);
        assert!((grid_minimum - worst.margin).abs() < 0.02);
    }

    #[test]
    fn margin_at_the_worst_rotation_is_the_worst_margin() {
        let forest = Triangle::gibbs_80_80_20();
        let candidate = path(&[(0.7, 0.1), (0.9, 0.8), (0.2, 1.1)]);
        let worst = worst_case(&candidate, &forest);

        let margin = margin_at_rotation(&candidate, &forest, worst.rotation);

        assert!(
            (margin - worst.margin).abs() < 1e-12,
            "{margin} vs {}",
            worst.margin
        );
    }

    #[test]
    fn does_not_depend_on_path_orientation() {
        let forest = Triangle::gibbs_80_80_20();
        let waypoints = [(0.7, 0.1), (0.9, 0.8), (0.2, 1.1)];
        let rotated: Vec<(f64, f64)> = waypoints
            .iter()
            .map(|&(x, y)| {
                let turned = Point::new(x, y).rotated(1.234);
                (turned.x, turned.y)
            })
            .collect();

        let original = worst_case(&path(&waypoints), &forest);
        let turned = worst_case(&path(&rotated), &forest);

        assert!((original.margin - turned.margin).abs() < 1e-12);
    }

    #[test]
    fn is_never_above_a_dense_rotation_sweep() {
        let forest = Triangle::gibbs_80_80_20();
        let candidate = path(&[(0.3, 0.7), (0.5, -0.8)]);
        let steps = 20_000;

        let worst = worst_case(&candidate, &forest);

        let swept_minimum = (0..steps)
            .map(|step| {
                let rotation = TAU * f64::from(step) / f64::from(steps);
                margin_at_rotation(&candidate, &forest, rotation)
            })
            .fold(f64::INFINITY, f64::min);
        assert!(
            worst.margin <= swept_minimum + 1e-12,
            "{} above {swept_minimum}",
            worst.margin
        );
    }

    fn angular_distance(first: f64, second: f64) -> f64 {
        let difference = (first - second).rem_euclid(TAU);
        difference.min(TAU - difference)
    }

    #[test]
    fn most_trapping_rotation_is_the_worst_case() {
        let forest = Triangle::gibbs_80_80_20();
        let candidate = path(&[(0.7, 0.1), (0.9, 0.8), (0.2, 1.1)]);

        let trapping = trapping_rotations(&candidate, &forest, 4, 0.1);

        assert_eq!(trapping[0], worst_case(&candidate, &forest));
    }

    #[test]
    fn trapping_rotations_are_sorted_and_separated() {
        let forest = Triangle::gibbs_80_80_20();
        let candidate = path(&[(0.7, 0.1), (0.9, 0.8), (0.2, 1.1)]);

        let trapping = trapping_rotations(&candidate, &forest, 4, 0.1);

        assert_eq!(trapping.len(), 4);
        assert!(
            trapping
                .windows(2)
                .all(|pair| pair[0].margin <= pair[1].margin)
        );
        for (index, first) in trapping.iter().enumerate() {
            for second in &trapping[index + 1..] {
                assert!(angular_distance(first.rotation, second.rotation) >= 0.1);
            }
        }
    }

    #[test]
    fn gibbs_path_escapes_exactly_at_its_own_scale() {
        let scale = escape_scale(&Polyline::gibbs_conjecture(), &Triangle::gibbs_80_80_20());

        assert!((scale - 1.0).abs() < 1e-9, "scale {scale}");
    }

    #[test]
    fn doubling_a_path_halves_its_escape_scale() {
        let forest = Triangle::gibbs_80_80_20();
        let waypoints = [(0.7, 0.1), (0.9, 0.8), (0.2, 1.1)];
        let doubled: Vec<(f64, f64)> = waypoints.iter().map(|&(x, y)| (2.0 * x, 2.0 * y)).collect();

        let original = escape_scale(&path(&waypoints), &forest);
        let twice = escape_scale(&path(&doubled), &forest);

        assert!(
            (original - 2.0 * twice).abs() < 1e-12,
            "{original} vs {twice}"
        );
    }

    #[test]
    fn tight_rotations_of_gibbs_path_have_zero_margin() {
        let forest = Triangle::gibbs_80_80_20();
        let gibbs = Polyline::gibbs_conjecture();

        let tight = tight_rotations(&gibbs, &forest, 1e-9, 1e-6);

        assert!(!tight.is_empty());
        assert!(
            tight
                .iter()
                .all(|rotation| margin_at_rotation(&gibbs, &forest, *rotation).abs() <= 1e-9)
        );
    }

    #[test]
    fn path_with_room_to_spare_has_no_tight_rotation() {
        let forest = Triangle::gibbs_80_80_20();
        let longer = path(&[(1.1, 0.0), (0.55, 1.1 * 3f64.sqrt() / 2.0)]);

        let tight = tight_rotations(&longer, &forest, 1e-9, 1e-6);

        assert!(tight.is_empty());
    }
}
