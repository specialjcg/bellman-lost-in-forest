//! Exact worst case of a path over every placement in a convex forest.
//!
//! For a fixed rotation, the translations that keep the whole path inside the
//! triangle form a homothet of the triangle, whose inradius is the deepest the
//! path can stay. Summing the three edge constraints weighted by the side
//! lengths (whose weighted outward normals cancel) gives that inradius in closed
//! form from the support function of the path. Only the rotation is left, and
//! between the angles where a support vertex changes the margin is a sinusoid,
//! so its minimum is found exactly.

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
struct Edge {
    length: f64,
    normal: Point,
    offset: f64,
}

fn edges(forest: &Triangle) -> Vec<Edge> {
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
    let weighted_slack: f64 = edges
        .iter()
        .map(|edge| {
            let support = vertices
                .iter()
                .map(|vertex| vertex.rotated(rotation).dot(edge.normal))
                .fold(f64::NEG_INFINITY, f64::max);
            edge.length * (support - edge.offset)
        })
        .sum();
    weighted_slack / perimeter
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

/// Critical rotation of the sinusoid followed on `[low, high]` when each edge
/// keeps the support vertex it has at the middle of the interval.
fn interior_minimum(vertices: &[Point], edges: &[Edge], low: f64, high: f64) -> Option<f64> {
    let middle = (low + high) / 2.0;
    let (cosine_weight, sine_weight) =
        edges
            .iter()
            .fold((0.0, 0.0), |(cosine_sum, sine_sum), edge| {
                let support = vertices
                    .iter()
                    .copied()
                    .max_by(|left, right| {
                        let left_value = left.rotated(middle).dot(edge.normal);
                        let right_value = right.rotated(middle).dot(edge.normal);
                        left_value.total_cmp(&right_value)
                    })
                    .unwrap_or(Point::ORIGIN);
                let quarter_turned = Point::new(-support.y, support.x);
                (
                    cosine_sum + edge.length * support.dot(edge.normal),
                    sine_sum + edge.length * quarter_turned.dot(edge.normal),
                )
            });
    let minimum = normalized(sine_weight.atan2(cosine_weight) + PI);
    (minimum > low && minimum < high).then_some(minimum)
}

/// Exact worst placement of `path` in `forest`, over all rotations and all
/// translations.
///
/// A positive margin is a lower bound on the true one (starts outside the
/// forest are allowed); a non-positive margin is exact.
#[must_use]
pub fn worst_case(path: &Polyline, forest: &Triangle) -> WorstCase {
    let vertices = path.vertices();
    let edges = edges(forest);
    let angles = breakpoints(vertices, &edges);
    angles
        .windows(2)
        .flat_map(|interval| {
            let [low, high] = [interval[0], interval[1]];
            [Some(low), interior_minimum(vertices, &edges, low, high)]
        })
        .flatten()
        .map(|rotation| WorstCase {
            rotation,
            margin: margin_at(vertices, &edges, rotation),
        })
        .min_by(|left, right| left.margin.total_cmp(&right.margin))
        .unwrap_or(WorstCase {
            rotation: 0.0,
            margin: f64::INFINITY,
        })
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
}
