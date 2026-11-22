//! Shortest path from the origin visiting half-planes in a fixed order.
//!
//! Primal: minimise `Σ ‖q_k − q_{k−1}‖` with `q_0 = 0` and `n_k·q_k ≥ c_k`.
//! Dual: maximise `Σ λ_k c_k` with `λ ≥ 0` and `‖Σ_{j≥k} λ_j n_j‖ ≤ 1` for all `k`.
//! Any dual-feasible `λ` proves a lower bound, which is what [`certify`] computes.

use clarabel::algebra::CscMatrix;
use clarabel::solver::{
    DefaultSettings, DefaultSolver, IPSolver, NonnegativeConeT, SecondOrderConeT, SolverStatus,
    SupportedConeT,
};
use thiserror::Error;

use crate::geometry::Point;

/// The closed half-plane `{q : normal·q ≥ offset}`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HalfPlane {
    pub normal: Point,
    pub offset: f64,
}

impl HalfPlane {
    /// Orthogonal projection of `point` onto the half-plane, identity inside.
    #[must_use]
    pub fn pushed_inside(self, point: Point) -> Point {
        let shortfall = self.offset - self.normal.dot(point);
        if shortfall <= 0.0 {
            return point;
        }
        point + self.normal.scaled(shortfall / self.normal.dot(self.normal))
    }
}

#[derive(Debug, Error)]
pub enum OrderedError {
    #[error("conic solver setup failed: {0}")]
    Setup(String),
    #[error("conic solver stopped with status {0}")]
    NotSolved(String),
}

/// Primal path and dual certificate of one ordered sub-problem.
#[derive(Debug, Clone, PartialEq)]
pub struct OrderedSolution {
    /// `q_1 … q_K`, the origin excluded.
    pub waypoints: Vec<Point>,
    /// Length of the primal path, an upper bound of the sub-problem.
    pub length: f64,
    /// Certified lower bound of the sub-problem.
    pub certified_bound: f64,
}

/// Solves the ordered visiting problem.
///
/// # Errors
/// Fails when the conic solver cannot be set up or does not converge.
pub fn solve_ordered(half_planes: &[HalfPlane]) -> Result<OrderedSolution, OrderedError> {
    if half_planes.is_empty() {
        return Ok(OrderedSolution {
            waypoints: Vec::new(),
            length: 0.0,
            certified_bound: 0.0,
        });
    }
    let problem = ConicProblem::build(half_planes);
    let settings = DefaultSettings {
        verbose: false,
        ..DefaultSettings::default()
    };
    let mut solver = DefaultSolver::new(
        &CscMatrix::zeros((problem.variable_count, problem.variable_count)),
        &problem.objective,
        &problem.constraints,
        &problem.right_hand_side,
        &problem.cones,
        settings,
    )
    .map_err(|error| OrderedError::Setup(error.to_string()))?;
    solver.solve();
    let solution = &solver.solution;
    if !matches!(
        solution.status,
        SolverStatus::Solved | SolverStatus::AlmostSolved
    ) {
        return Err(OrderedError::NotSolved(format!("{:?}", solution.status)));
    }
    // Interior-point iterates may sit slightly outside the feasible set; pushing
    // them in makes `length` the length of a genuinely feasible path.
    let waypoints: Vec<Point> = solution.x[..2 * half_planes.len()]
        .chunks_exact(2)
        .zip(half_planes)
        .map(|(coordinates, half_plane)| {
            half_plane.pushed_inside(Point::new(coordinates[0], coordinates[1]))
        })
        .collect();
    // Rows 0..K are the half-plane constraints, so their duals are the λ_k.
    let multipliers = &solution.z[..half_planes.len()];
    Ok(OrderedSolution {
        length: path_length(&waypoints),
        certified_bound: certify(half_planes, multipliers),
        waypoints,
    })
}

/// Lower bound proved by `multipliers`, after scaling them into dual feasibility.
#[must_use]
pub fn certify(half_planes: &[HalfPlane], multipliers: &[f64]) -> f64 {
    let clamped: Vec<f64> = multipliers.iter().map(|value| value.max(0.0)).collect();
    let mut suffix_sum = Point::ORIGIN;
    let mut largest_suffix_norm: f64 = 0.0;
    for (half_plane, multiplier) in half_planes.iter().zip(&clamped).rev() {
        suffix_sum = suffix_sum + half_plane.normal.scaled(*multiplier);
        largest_suffix_norm = largest_suffix_norm.max(suffix_sum.norm());
    }
    let dual_objective: f64 = half_planes
        .iter()
        .zip(&clamped)
        .map(|(half_plane, multiplier)| multiplier * half_plane.offset)
        .sum();
    dual_objective / largest_suffix_norm.max(1.0)
}

fn path_length(waypoints: &[Point]) -> f64 {
    waypoints
        .iter()
        .fold((Point::ORIGIN, 0.0), |(previous, total), waypoint| {
            (*waypoint, total + (*waypoint - previous).norm())
        })
        .1
}

/// Clarabel form `A x + s = b`, `s ∈ K`, minimise `cᵀx`.
///
/// Variables: `q_1 … q_K` (2 each), then `t_1 … t_K`.
/// Rows: `K` non-negative half-plane rows, then one 3-row cone
/// `(t_k, q_k − q_{k−1})` per step.
struct ConicProblem {
    variable_count: usize,
    objective: Vec<f64>,
    constraints: CscMatrix<f64>,
    right_hand_side: Vec<f64>,
    cones: Vec<SupportedConeT<f64>>,
}

impl ConicProblem {
    fn build(half_planes: &[HalfPlane]) -> Self {
        let step_count = half_planes.len();
        let variable_count = 3 * step_count;
        let length_variable = |step: usize| 2 * step_count + step;
        let mut triplets = Triplets::default();
        let mut right_hand_side = Vec::with_capacity(4 * step_count);
        for (step, half_plane) in half_planes.iter().enumerate() {
            triplets.push(step, 2 * step, -half_plane.normal.x);
            triplets.push(step, 2 * step + 1, -half_plane.normal.y);
            right_hand_side.push(-half_plane.offset);
        }
        for step in 0..step_count {
            let cone_row = step_count + 3 * step;
            triplets.push(cone_row, length_variable(step), -1.0);
            for axis in 0..2 {
                triplets.push(cone_row + 1 + axis, 2 * step + axis, -1.0);
                if step > 0 {
                    triplets.push(cone_row + 1 + axis, 2 * (step - 1) + axis, 1.0);
                }
            }
        }
        right_hand_side.resize(4 * step_count, 0.0);
        let mut objective = vec![0.0; variable_count];
        objective[2 * step_count..].fill(1.0);
        let mut cones = vec![NonnegativeConeT(step_count)];
        cones.extend((0..step_count).map(|_| SecondOrderConeT(3)));
        Self {
            variable_count,
            objective,
            constraints: triplets.into_matrix(4 * step_count, variable_count),
            right_hand_side,
            cones,
        }
    }
}

#[derive(Default)]
struct Triplets {
    rows: Vec<usize>,
    columns: Vec<usize>,
    values: Vec<f64>,
}

impl Triplets {
    fn push(&mut self, row: usize, column: usize, value: f64) {
        self.rows.push(row);
        self.columns.push(column);
        self.values.push(value);
    }

    fn into_matrix(self, row_count: usize, column_count: usize) -> CscMatrix<f64> {
        CscMatrix::new_from_triplets(
            row_count,
            column_count,
            self.rows,
            self.columns,
            self.values,
        )
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;

    const TOLERANCE: f64 = 1e-6;

    fn half_plane(normal_x: f64, normal_y: f64, offset: f64) -> HalfPlane {
        HalfPlane {
            normal: Point::new(normal_x, normal_y),
            offset,
        }
    }

    #[test]
    fn empty_sequence_costs_nothing() {
        let solution = solve_ordered(&[]).expect("solvable");

        assert_eq!(solution.length, 0.0);
        assert_eq!(solution.certified_bound, 0.0);
    }

    #[test]
    fn single_half_plane_costs_its_distance_to_origin() {
        let solution = solve_ordered(&[half_plane(0.0, 2.0, 1.0)]).expect("solvable");

        assert!((solution.length - 0.5).abs() < TOLERANCE);
        assert!((solution.certified_bound - 0.5).abs() < TOLERANCE);
    }

    #[test]
    fn one_point_can_serve_two_consecutive_half_planes() {
        let sequence = [half_plane(1.0, 0.0, 1.0), half_plane(0.0, 1.0, 1.0)];

        let solution = solve_ordered(&sequence).expect("solvable");

        assert!((solution.certified_bound - 2f64.sqrt()).abs() < TOLERANCE);
    }

    #[test]
    fn opposite_half_planes_force_a_return_trip() {
        let sequence = [half_plane(1.0, 0.0, 1.0), half_plane(-1.0, 0.0, 1.0)];

        let solution = solve_ordered(&sequence).expect("solvable");

        assert!((solution.certified_bound - 3.0).abs() < TOLERANCE);
    }

    #[test]
    fn pushed_inside_projects_outside_points_and_keeps_inside_ones() {
        let constraint = half_plane(0.0, 2.0, 1.0);

        let projected = constraint.pushed_inside(Point::new(3.0, -1.0));
        let untouched = constraint.pushed_inside(Point::new(3.0, 1.0));

        assert!((projected - Point::new(3.0, 0.5)).norm() < 1e-12);
        assert_eq!(untouched, Point::new(3.0, 1.0));
    }

    #[test]
    fn certify_scales_infeasible_multipliers_down() {
        let bound = certify(&[half_plane(1.0, 0.0, 1.0)], &[10.0]);

        assert!((bound - 1.0).abs() < 1e-12);
    }

    #[test]
    fn certify_ignores_negative_multipliers() {
        let bound = certify(&[half_plane(1.0, 0.0, 1.0)], &[-3.0]);

        assert_eq!(bound, 0.0);
    }

    fn arbitrary_half_plane() -> impl Strategy<Value = HalfPlane> {
        (0.0..std::f64::consts::TAU, 0.1..2.0_f64).prop_map(|(angle, offset)| HalfPlane {
            normal: Point::new(1.0, 0.0).rotated(angle),
            offset,
        })
    }

    proptest! {
        #[test]
        fn certificate_matches_primal_length(
            sequence in prop::collection::vec(arbitrary_half_plane(), 1..5),
        ) {
            let solution = solve_ordered(&sequence).expect("solvable");

            prop_assert!(solution.certified_bound <= solution.length + 1e-9);
            prop_assert!(solution.length - solution.certified_bound < 1e-5);
        }
    }
}
