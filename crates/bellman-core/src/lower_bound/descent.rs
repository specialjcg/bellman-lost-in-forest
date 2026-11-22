//! Fast approximate solver of the ordered visiting problem.
//!
//! Block-coordinate descent: each waypoint, its neighbours fixed, has a
//! closed-form optimum. The result is only approximately optimal (coordinate
//! descent can stall where consecutive waypoints coincide), but the dual
//! certificate read from the path is always valid, so callers lose tightness,
//! never correctness.

use crate::geometry::{HalfPlane, Point};
use crate::lower_bound::ordered::{
    OrderedError, OrderedSolution, certify, path_length, solve_ordered,
};

/// Largest accepted gap between the descent length and its certificate
/// before falling back to the conic solver.
pub const CERTIFICATE_GAP: f64 = 1e-7;

/// Solution of [`solve_warm`], with which solver produced it.
#[derive(Debug, Clone, PartialEq)]
pub struct WarmSolution {
    pub solution: OrderedSolution,
    pub used_fallback: bool,
}

/// Descent from `initial`, then Clarabel when the certificate is not tight.
///
/// # Errors
/// Fails when the fallback conic solver fails.
pub fn solve_warm(
    half_planes: &[HalfPlane],
    initial: &[Point],
) -> Result<WarmSolution, OrderedError> {
    let descent = solve_by_descent(half_planes, initial);
    if descent.length - descent.certified_bound <= CERTIFICATE_GAP {
        return Ok(WarmSolution {
            solution: descent,
            used_fallback: false,
        });
    }
    Ok(WarmSolution {
        solution: solve_ordered(half_planes)?,
        used_fallback: true,
    })
}

/// Sweeps stop when one sweep shortens the path by less than this.
const CONVERGENCE_TOLERANCE: f64 = 1e-13;
const MAX_SWEEPS: usize = 500;
/// Segments shorter than this have no reliable direction.
const DEGENERATE_LENGTH: f64 = 1e-12;

/// Runs the descent from `initial` (one waypoint per half-plane).
#[must_use]
pub fn solve_by_descent(half_planes: &[HalfPlane], initial: &[Point]) -> OrderedSolution {
    debug_assert_eq!(half_planes.len(), initial.len());
    let mut waypoints: Vec<Point> = half_planes
        .iter()
        .zip(initial)
        .map(|(half_plane, start)| half_plane.pushed_inside(*start))
        .collect();
    let mut length = path_length(&waypoints);
    for _ in 0..MAX_SWEEPS {
        for index in 0..waypoints.len() {
            let previous = index
                .checked_sub(1)
                .map_or(Point::ORIGIN, |before| waypoints[before]);
            let next = waypoints.get(index + 1).copied();
            waypoints[index] = best_waypoint(half_planes[index], previous, next);
        }
        let shorter_length = path_length(&waypoints);
        let improvement = length - shorter_length;
        length = shorter_length;
        if improvement < CONVERGENCE_TOLERANCE {
            break;
        }
    }
    OrderedSolution {
        certified_bound: certify(half_planes, &path_multipliers(half_planes, &waypoints)),
        length,
        waypoints,
    }
}

/// Point of `half_plane` minimising `‖q − previous‖ + ‖q − next‖`
/// (or `‖q − previous‖` for the last waypoint).
fn best_waypoint(half_plane: HalfPlane, previous: Point, next: Option<Point>) -> Point {
    let Some(next) = next else {
        return half_plane.pushed_inside(previous);
    };
    if half_plane.contains(previous) {
        return previous;
    }
    if half_plane.contains(next) {
        return next;
    }
    // Both neighbours lie outside, on the same side of the boundary line:
    // reflect `next` across it and cut the straight segment.
    let normal = half_plane.normal;
    let next_gap = half_plane.offset - normal.dot(next);
    let reflected_next = next + normal.scaled(2.0 * next_gap / normal.dot(normal));
    let previous_gap = half_plane.offset - normal.dot(previous);
    let fraction = previous_gap / (previous_gap + next_gap);
    previous + (reflected_next - previous).scaled(fraction)
}

/// KKT multipliers read from the path: `λ_k n_k = u_k − u_{k+1}`, `u_k` the unit
/// direction of segment `k`. A degenerate segment inherits the next direction.
fn path_multipliers(half_planes: &[HalfPlane], waypoints: &[Point]) -> Vec<f64> {
    let mut multipliers = vec![0.0; half_planes.len()];
    let mut next_direction = Point::ORIGIN;
    for index in (0..waypoints.len()).rev() {
        let previous = index
            .checked_sub(1)
            .map_or(Point::ORIGIN, |before| waypoints[before]);
        let segment = waypoints[index] - previous;
        let segment_length = segment.norm();
        let direction = if segment_length > DEGENERATE_LENGTH {
            segment.scaled(1.0 / segment_length)
        } else {
            next_direction
        };
        let normal = half_planes[index].normal;
        multipliers[index] =
            ((direction - next_direction).dot(normal) / normal.dot(normal)).max(0.0);
        next_direction = direction;
    }
    multipliers
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;

    fn half_plane(normal_x: f64, normal_y: f64, offset: f64) -> HalfPlane {
        HalfPlane {
            normal: Point::new(normal_x, normal_y),
            offset,
        }
    }

    #[test]
    fn single_half_plane_is_reached_by_projection() {
        let solution = solve_by_descent(&[half_plane(0.0, 2.0, 1.0)], &[Point::new(5.0, 5.0)]);

        assert!((solution.length - 0.5).abs() < 1e-12);
        assert!((solution.certified_bound - 0.5).abs() < 1e-12);
    }

    #[test]
    fn opposite_half_planes_need_a_return_trip() {
        let sequence = [half_plane(1.0, 0.0, 1.0), half_plane(-1.0, 0.0, 1.0)];

        let solution = solve_by_descent(&sequence, &[Point::new(3.0, 2.0), Point::new(-3.0, 2.0)]);

        assert!((solution.length - 3.0).abs() < 1e-9);
        assert!((solution.certified_bound - 3.0).abs() < 1e-9);
    }

    #[test]
    fn far_side_turn_reflects_across_the_middle_line() {
        // Visit y >= 1, then x >= 2, then y <= -1; reference value from Clarabel.
        let sequence = [
            half_plane(0.0, 1.0, 1.0),
            half_plane(1.0, 0.0, 2.0),
            half_plane(0.0, -1.0, 1.0),
        ];
        let reference = solve_ordered(&sequence).expect("solvable");

        let solution = solve_by_descent(&sequence, &[Point::ORIGIN; 3]);

        assert!((solution.length - reference.length).abs() < 1e-6);
    }

    #[test]
    fn converged_descent_needs_no_fallback() {
        let warm = solve_warm(&[half_plane(1.0, 1.0, 1.0)], &[Point::ORIGIN]).expect("solvable");

        assert!(!warm.used_fallback);
    }

    fn arbitrary_half_plane() -> impl Strategy<Value = HalfPlane> {
        (0.0..std::f64::consts::TAU, 0.1..2.0_f64).prop_map(|(angle, offset)| HalfPlane {
            normal: Point::new(1.0, 0.0).rotated(angle),
            offset,
        })
    }

    proptest! {
        #[test]
        fn descent_certificate_never_exceeds_the_true_optimum(
            sequence in prop::collection::vec(arbitrary_half_plane(), 1..8),
        ) {
            let reference = solve_ordered(&sequence).expect("solvable");
            let initial = vec![Point::ORIGIN; sequence.len()];

            let solution = solve_by_descent(&sequence, &initial);

            prop_assert!(solution.certified_bound <= reference.length + 1e-9);
            prop_assert!(solution.certified_bound <= solution.length + 1e-12);
        }

        #[test]
        fn warm_solution_is_tight_whichever_solver_ran(
            sequence in prop::collection::vec(arbitrary_half_plane(), 1..8),
        ) {
            let reference = solve_ordered(&sequence).expect("solvable");
            let initial = vec![Point::ORIGIN; sequence.len()];

            let warm = solve_warm(&sequence, &initial).expect("solvable");

            prop_assert!(warm.solution.certified_bound <= reference.length + 1e-9);
            prop_assert!(reference.length - warm.solution.certified_bound < 1e-5);
        }

        #[test]
        fn descent_path_visits_every_half_plane(
            sequence in prop::collection::vec(arbitrary_half_plane(), 1..8),
        ) {
            let initial = vec![Point::ORIGIN; sequence.len()];

            let solution = solve_by_descent(&sequence, &initial);

            for (half_plane, waypoint) in sequence.iter().zip(&solution.waypoints) {
                prop_assert!(half_plane.normal.dot(*waypoint) >= half_plane.offset - 1e-12);
            }
        }
    }
}
