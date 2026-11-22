//! Does a path leave the forest from a given placement?
//!
//! The hiker stands at the origin of the path frame. A placement says where the
//! hiker really is inside the forest (`start`, forest frame) and how the path
//! frame is rotated relative to the forest (`rotation`).

use crate::geometry::{HalfPlane, Point, Triangle};
use crate::path::Polyline;

/// Slack accepted when a path only grazes the boundary. Tight placements of an
/// optimal path touch the boundary exactly, so rounding must not count as failure.
pub const BOUNDARY_TOLERANCE: f64 = 1e-9;

/// Unknown position and orientation of the hiker.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Placement {
    pub start: Point,
    pub rotation: f64,
}

impl Placement {
    #[must_use]
    pub fn apply(self, point: Point) -> Point {
        self.start + point.rotated(self.rotation)
    }

    /// The three exit half-planes of the forest, expressed in the path frame:
    /// a path point `q` is outside the forest iff it lies in one of them.
    #[must_use]
    pub fn exit_half_planes(self, forest: &Triangle) -> [HalfPlane; 3] {
        let mut half_planes = [HalfPlane {
            normal: Point::ORIGIN,
            offset: 0.0,
        }; 3];
        for (half_plane, (outward_normal, point_on_line)) in
            half_planes.iter_mut().zip(forest.outward_edge_lines())
        {
            *half_plane = HalfPlane {
                normal: outward_normal.rotated(-self.rotation),
                offset: (point_on_line - self.start).dot(outward_normal),
            };
        }
        half_planes
    }
}

/// True when the path reaches the boundary or beyond for this placement.
///
/// The forest is convex, so a segment between interior points stays inside:
/// checking the vertices suffices.
#[must_use]
pub fn escapes(path: &Polyline, forest: &Triangle, placement: Placement) -> bool {
    escape_margin(path.vertices().iter().copied(), forest, placement) >= -BOUNDARY_TOLERANCE
}

/// How far beyond the boundary the path gets for this placement: non-negative
/// when it escapes, minus the depth of its farthest-reaching vertex otherwise.
#[must_use]
pub fn escape_margin(
    vertices: impl IntoIterator<Item = Point>,
    forest: &Triangle,
    placement: Placement,
) -> f64 {
    vertices
        .into_iter()
        .map(|vertex| forest.outside_excess(placement.apply(vertex)))
        .fold(f64::NEG_INFINITY, f64::max)
}

/// Grid of placements: strictly interior barycentric points, weights
/// `(i, j, k)` with `i, j, k >= 1` and `i + j + k = position_steps`,
/// times `angle_steps` evenly spaced rotations.
#[must_use]
pub fn placement_grid(forest: &Triangle, position_steps: u32, angle_steps: u32) -> Vec<Placement> {
    let starts: Vec<Point> = (1..position_steps)
        .flat_map(|first| {
            (1..position_steps.saturating_sub(first)).map(move |second| (first, second))
        })
        .map(|(first, second)| {
            let third = position_steps - first - second;
            forest.barycentric_point([first, second, third].map(f64::from))
        })
        .collect();
    let angle_step = std::f64::consts::TAU / f64::from(angle_steps.max(1));
    starts
        .iter()
        .flat_map(|start| {
            (0..angle_steps).map(move |index| Placement {
                start: *start,
                rotation: f64::from(index) * angle_step,
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;

    #[test]
    fn gibbs_path_escapes_every_grid_placement() {
        let forest = Triangle::gibbs_80_80_20();
        let path = Polyline::gibbs_conjecture();

        let failure = placement_grid(&forest, 40, 360)
            .into_iter()
            .find(|placement| !escapes(&path, &forest, *placement));

        assert_eq!(failure, None);
    }

    #[test]
    fn unit_segment_fails_from_incenter_along_axis() {
        let forest = Triangle::gibbs_80_80_20();
        let path = Polyline::from_origin(&[Point::new(0.0, 1.0)]).expect("valid path");
        let placement = Placement {
            start: forest.incenter(),
            rotation: 0.0,
        };

        let has_escaped = escapes(&path, &forest, placement);

        assert!(!has_escaped);
    }

    #[test]
    fn grid_has_one_placement_per_interior_point_and_angle() {
        let forest = Triangle::gibbs_80_80_20();

        let grid = placement_grid(&forest, 4, 10);

        // Strictly interior weights (i, j, k >= 1, i + j + k = 4): 3 points.
        assert_eq!(grid.len(), 3 * 10);
    }

    #[test]
    fn smallest_grid_starts_at_centroid() {
        let forest = Triangle::gibbs_80_80_20();

        let grid = placement_grid(&forest, 3, 1);

        let centroid = forest.barycentric_point([1.0, 1.0, 1.0]);
        assert_eq!(grid.len(), 1);
        assert!((grid[0].start - centroid).norm() < 1e-12);
    }

    #[test]
    fn grid_rotations_are_evenly_spaced_over_full_turn() {
        let forest = Triangle::gibbs_80_80_20();

        let rotations: Vec<f64> = placement_grid(&forest, 3, 4)
            .iter()
            .map(|placement| placement.rotation)
            .collect();

        let quarter = std::f64::consts::FRAC_PI_2;
        let expected = [0.0, quarter, 2.0 * quarter, 3.0 * quarter];
        assert!(
            rotations
                .iter()
                .zip(expected)
                .all(|(actual, wanted)| (actual - wanted).abs() < 1e-12)
        );
    }

    #[test]
    fn path_ending_exactly_on_boundary_escapes() {
        let forest = Triangle::gibbs_80_80_20();
        let path = Polyline::from_origin(&[Point::new(0.5, 0.0)]).expect("valid path");
        let placement = Placement {
            start: Point::new(0.0, 0.5),
            rotation: -std::f64::consts::FRAC_PI_2,
        };

        let has_escaped = escapes(&path, &forest, placement);

        assert!(has_escaped);
    }

    #[test]
    fn exit_half_planes_from_incenter_lie_at_inradius() {
        let forest = Triangle::gibbs_80_80_20();
        let placement = Placement {
            start: forest.incenter(),
            rotation: 1.0,
        };

        let half_planes = placement.exit_half_planes(&forest);

        assert!(
            half_planes
                .iter()
                .all(|half_plane| (half_plane.offset - forest.inradius()).abs() < 1e-12)
        );
    }

    proptest! {
        #[test]
        fn segment_shorter_than_inradius_never_escapes_from_incenter(
            rotation in 0.0..std::f64::consts::TAU,
            length_fraction in 0.01..0.99_f64,
        ) {
            let forest = Triangle::gibbs_80_80_20();
            let length = forest.inradius() * length_fraction;
            let path = Polyline::from_origin(&[Point::new(length, 0.0)]).expect("valid path");
            let placement = Placement { start: forest.incenter(), rotation };

            prop_assert!(!escapes(&path, &forest, placement));
        }

        #[test]
        fn point_escapes_iff_it_lies_in_an_exit_half_plane(
            rotation in 0.0..std::f64::consts::TAU,
            first_weight in 0.05..1.0_f64,
            second_weight in 0.05..1.0_f64,
            target_x in -4.0..4.0_f64,
            target_y in -4.0..4.0_f64,
        ) {
            let forest = Triangle::gibbs_80_80_20();
            let start = forest.barycentric_point([first_weight, second_weight, 0.5]);
            let placement = Placement { start, rotation };
            let target = Point::new(target_x, target_y);
            let path = Polyline::from_origin(&[target]).expect("valid path");

            let in_half_plane = placement
                .exit_half_planes(&forest)
                .iter()
                .any(|half_plane| half_plane.normal.dot(target) >= half_plane.offset - BOUNDARY_TOLERANCE);

            prop_assert_eq!(escapes(&path, &forest, placement), in_half_plane);
        }
    }
}
