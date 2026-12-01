//! First-order local optimality of an escape path.

use clarabel::algebra::CscMatrix;
use clarabel::solver::{
    DefaultSettingsBuilder, DefaultSolver, IPSolver, NonnegativeConeT, SolverStatus,
};
use thiserror::Error;

use crate::geometry::{Point, Triangle};
use crate::path::Polyline;
use crate::worst_case::{edges, escape_scale, tight_rotations, weighted_offset, weighted_support};

/// Tight rotations closer than this are the same rotation.
const TIGHT_SEPARATION: f64 = 1e-6;
/// Most combinations of support vertices tried, one linear program each.
const MAX_CHOICES: usize = 1 << 16;
/// Vertices whose support differs by less than this tie: breakpoints are
/// computed as exact ties, up to rounding.
const TIE_TOLERANCE: f64 = 1e-9;
/// Smallest decrease of the scaled length a descent step must achieve.
const MIN_DECREASE: f64 = 1e-15;

#[derive(Debug, Error)]
pub enum LocalError {
    #[error("the path escapes with room to spare: no tight rotation")]
    NoTightRotation,
    #[error("{0} choices of support vertices, more than {MAX_CHOICES}")]
    TooManyChoices(usize),
    #[error("solver setup failed: {0}")]
    Setup(String),
    #[error("linear program not solved: {0}")]
    NotSolved(String),
}

/// Best first-order improvement of the scaled length.
#[derive(Debug, Clone, PartialEq)]
pub struct FirstOrder {
    /// Directional derivative of the scaled length along `direction`: negative
    /// when some perturbation shortens the path, zero at a critical path.
    pub slope: f64,
    /// Displacement of every vertex after the start, each coordinate in `[-1, 1]`.
    pub direction: Vec<Point>,
    /// Tight rotations with their normalized dual weights.
    pub weights: Vec<(f64, f64)>,
}

/// Length of `path` once scaled just enough to escape every placement.
#[must_use]
pub fn scaled_length(path: &Polyline, forest: &Triangle) -> f64 {
    path.length() * escape_scale(path, forest)
}

/// First-order change of the weighted support at a tight rotation, as a
/// linear form in the vertex displacements: coefficient per vertex.
type Functional = Vec<(usize, Point)>;

/// A local minimum of the weighted support close to the smallest one: its
/// rotation, its excess over the smallest, and the candidate first-order
/// changes of its value.
struct TightSupport {
    rotation: f64,
    excess: f64,
    functionals: Vec<Functional>,
}

/// A vertex supporting an edge at a tight rotation: the slope in the rotation
/// of its term `ℓ_e v·R₋θ n_e`, and its gradient `ℓ_e R₋θ n_e` in the vertex.
#[derive(Clone, Copy)]
struct Supporter {
    vertex: usize,
    slope: f64,
    gradient: Point,
}

/// Local minima of the weighted support of a tight `path` within `band` of the
/// escape margin; breakpoints that are not local minima admit no stationary
/// weights and are dropped.
fn tight_supports(path: &Polyline, forest: &Triangle, band: f64) -> Vec<TightSupport> {
    let vertices = path.vertices();
    let edges = edges(forest);
    let offset = weighted_offset(&edges);
    tight_rotations(path, forest, band, TIGHT_SEPARATION)
        .into_iter()
        .filter_map(|rotation| {
            let supporters: Vec<Vec<Supporter>> = edges
                .iter()
                .map(|edge| {
                    let turned = edge.normal.rotated(-rotation);
                    let turning = Point::new(turned.y, -turned.x);
                    let support = vertices
                        .iter()
                        .map(|vertex| vertex.dot(turned))
                        .fold(f64::NEG_INFINITY, f64::max);
                    (0..vertices.len())
                        .filter(|&index| vertices[index].dot(turned) >= support - TIE_TOLERANCE)
                        .map(|index| Supporter {
                            vertex: index,
                            slope: edge.length * vertices[index].dot(turning),
                            gradient: turned.scaled(edge.length),
                        })
                        .collect()
                })
                .collect();
            let functionals = stationary_functionals(&supporters, TIE_TOLERANCE.sqrt());
            (!functionals.is_empty()).then(|| TightSupport {
                rotation,
                excess: (weighted_support(vertices, &edges, rotation) - offset).max(0.0),
                functionals,
            })
        })
        .collect()
}

/// Near a tight rotation the weighted support is `Σ_e max_k (t·s_ek + ε·g_ek)`
/// to first order, so its minimum over `t` moves by
/// `ε·min_t Σ_e max_k(t·s_ek + g_ek)`. By duality that is the largest `Σ μ_ek g_ek` over weights summing
/// to one per edge with `Σ μ_ek s_ek = 0`, reached at a vertex of that
/// polytope: pure choices with zero total slope, or one edge mixing two
/// supporters of opposite slopes.
fn stationary_functionals(supporters: &[Vec<Supporter>], slope_tolerance: f64) -> Vec<Functional> {
    let mut functionals = Vec::new();
    for pure in pure_choices(supporters) {
        let total: f64 = pure.iter().map(|supporter| supporter.slope).sum();
        if total.abs() <= slope_tolerance {
            functionals.push(
                pure.iter()
                    .map(|supporter| (supporter.vertex, supporter.gradient))
                    .collect(),
            );
        }
    }
    for (mixed, candidates) in supporters.iter().enumerate() {
        let others: Vec<Vec<Supporter>> = supporters
            .iter()
            .enumerate()
            .filter(|&(edge, _)| edge != mixed)
            .map(|(_, edge_supporters)| edge_supporters.clone())
            .collect();
        for (position, first) in candidates.iter().enumerate() {
            for second in &candidates[position + 1..] {
                let spread = first.slope - second.slope;
                if spread.abs() <= slope_tolerance {
                    continue;
                }
                for pure in pure_choices(&others) {
                    let rest: f64 = pure.iter().map(|supporter| supporter.slope).sum();
                    let weight = (-rest - second.slope) / spread;
                    if weight > 0.0 && weight < 1.0 {
                        let mut functional: Functional = pure
                            .iter()
                            .map(|supporter| (supporter.vertex, supporter.gradient))
                            .collect();
                        functional.push((first.vertex, first.gradient.scaled(weight)));
                        functional.push((second.vertex, second.gradient.scaled(1.0 - weight)));
                        functionals.push(functional);
                    }
                }
            }
        }
    }
    functionals
}

/// Every way of picking one supporter per edge.
fn pure_choices(supporters: &[Vec<Supporter>]) -> Vec<Vec<Supporter>> {
    supporters
        .iter()
        .fold(vec![Vec::new()], |partial, edge_supporters| {
            partial
                .iter()
                .flat_map(|chosen| {
                    edge_supporters.iter().map(move |supporter| {
                        let mut extended = chosen.clone();
                        extended.push(*supporter);
                        extended
                    })
                })
                .collect()
        })
}

/// Steepest first-order change of the scaled length of a tight `path` over
/// displacements of its vertices.
///
/// The minimum weighted support moves, to first order, by its smallest change
/// over the tight rotations, where each edge follows its best supporting
/// vertex; that best vertex is a choice, so one linear program is solved per
/// combination of choices and the steepest kept.
///
/// # Errors
/// Fails when the path is not tight, when ties allow too many combinations,
/// or when a linear program cannot be solved.
pub fn first_order(
    path: &Polyline,
    forest: &Triangle,
    tolerance: f64,
) -> Result<FirstOrder, LocalError> {
    steepest_step(path, forest, tolerance, 1.0)
}

/// Best displacement within `radius` per coordinate, by the first-order model
/// of the local minima of the weighted support within `band` of the smallest.
fn steepest_step(
    path: &Polyline,
    forest: &Triangle,
    band: f64,
    radius: f64,
) -> Result<FirstOrder, LocalError> {
    let supports = tight_supports(path, forest, band);
    if supports.is_empty() {
        return Err(LocalError::NoTightRotation);
    }
    let radices: Vec<usize> = supports
        .iter()
        .map(|support| support.functionals.len())
        .collect();
    let choice_count = radices
        .iter()
        .try_fold(1usize, |product, &radix| product.checked_mul(radix))
        .filter(|&count| count <= MAX_CHOICES)
        .ok_or(LocalError::TooManyChoices(
            radices
                .iter()
                .map(|&radix| radix.min(MAX_CHOICES))
                .product(),
        ))?;
    let program = DescentProgram::new(path, forest);
    let mut best: Option<FirstOrder> = None;
    for choice in 0..choice_count {
        let supporting = choice_digits(choice, &radices);
        let order = program.solve(&supports, &supporting, radius)?;
        if best.as_ref().is_none_or(|kept| order.slope < kept.slope) {
            best = Some(order);
        }
    }
    best.ok_or(LocalError::NoTightRotation)
}

/// Mixed-radix digits of `choice`, one per tight rotation.
fn choice_digits(mut choice: usize, radices: &[usize]) -> Vec<usize> {
    radices
        .iter()
        .map(|&radix| {
            let digit = choice % radix;
            choice /= radix;
            digit
        })
        .collect()
}

/// Variables: the displacement of every vertex after the start, then the
/// first-order change of the minimum weighted support.
struct DescentProgram {
    free_vertices: usize,
    length_gradient: Vec<f64>,
    support_weight: f64,
}

impl DescentProgram {
    fn new(path: &Polyline, forest: &Triangle) -> Self {
        let vertices = path.vertices();
        let free_vertices = vertices.len() - 1;
        let mut length_gradient = vec![0.0; 2 * free_vertices];
        for (start, segment) in vertices.windows(2).enumerate() {
            let difference = segment[1] - segment[0];
            let tangent = difference.scaled(1.0 / difference.norm());
            length_gradient[2 * start] += tangent.x;
            length_gradient[2 * start + 1] += tangent.y;
            if start > 0 {
                length_gradient[2 * (start - 1)] -= tangent.x;
                length_gradient[2 * (start - 1) + 1] -= tangent.y;
            }
        }
        Self {
            free_vertices,
            length_gradient,
            support_weight: path.length() / weighted_offset(&edges(forest)),
        }
    }

    fn solve(
        &self,
        supports: &[TightSupport],
        supporting: &[usize],
        radius: f64,
    ) -> Result<FirstOrder, LocalError> {
        let coordinates = 2 * self.free_vertices;
        let change = coordinates;
        let mut objective = self.length_gradient.clone();
        objective.push(-self.support_weight);
        let mut rows = Vec::new();
        let mut columns = Vec::new();
        let mut values = Vec::new();
        for (row, (support, &chosen)) in supports.iter().zip(supporting).enumerate() {
            rows.push(row);
            columns.push(change);
            values.push(1.0);
            let mut per_vertex = vec![Point::ORIGIN; self.free_vertices + 1];
            for &(vertex, coefficient) in &support.functionals[chosen] {
                per_vertex[vertex] = per_vertex[vertex] + coefficient;
            }
            for (vertex, coefficient) in per_vertex.iter().enumerate().skip(1) {
                let column = 2 * (vertex - 1);
                rows.extend([row, row]);
                columns.extend([column, column + 1]);
                values.extend([-coefficient.x, -coefficient.y]);
            }
        }
        let box_start = supports.len();
        for coordinate in 0..coordinates {
            rows.extend([box_start + 2 * coordinate, box_start + 2 * coordinate + 1]);
            columns.extend([coordinate, coordinate]);
            values.extend([1.0, -1.0]);
        }
        let row_count = box_start + 2 * coordinates;
        let mut right_hand_side: Vec<f64> = supports.iter().map(|support| support.excess).collect();
        right_hand_side.resize(row_count, radius);
        let constraints =
            CscMatrix::new_from_triplets(row_count, coordinates + 1, rows, columns, values);
        let settings = DefaultSettingsBuilder::default()
            .verbose(false)
            .build()
            .map_err(|error| LocalError::Setup(error.to_string()))?;
        let mut solver = DefaultSolver::new(
            &CscMatrix::zeros((coordinates + 1, coordinates + 1)),
            &objective,
            &constraints,
            &right_hand_side,
            &[NonnegativeConeT(row_count)],
            settings,
        )
        .map_err(|error| LocalError::Setup(error.to_string()))?;
        solver.solve();
        let solution = &solver.solution;
        if !matches!(
            solution.status,
            SolverStatus::Solved | SolverStatus::AlmostSolved
        ) {
            return Err(LocalError::NotSolved(format!("{:?}", solution.status)));
        }
        let duals = &solution.z[..supports.len()];
        let total: f64 = duals.iter().sum();
        Ok(FirstOrder {
            slope: solution.obj_val,
            direction: solution.x[..coordinates]
                .chunks_exact(2)
                .map(|pair| Point::new(pair[0], pair[1]))
                .collect(),
            weights: supports
                .iter()
                .zip(duals)
                .map(|(support, dual)| (support.rotation, dual / total))
                .collect(),
        })
    }
}

/// Trust-region descent of the scaled length by successive linear programs.
#[derive(Debug, Clone, Copy)]
pub struct DescentSettings {
    /// Most steps taken.
    pub iterations: usize,
    /// Margin within which local minima of the weighted support enter the model.
    pub band: f64,
    /// First trust radius, per coordinate.
    pub radius: f64,
    /// Stop once the trust radius falls below this.
    pub smallest_radius: f64,
}

impl Default for DescentSettings {
    fn default() -> Self {
        Self {
            iterations: 2_000,
            band: 1e-3,
            radius: 1e-2,
            smallest_radius: 1e-12,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Descent {
    /// Last path reached, scaled to escape exactly.
    pub path: Polyline,
    pub scaled_length: f64,
    pub steps: usize,
}

/// Lowers the scaled length of `path` from its tight rescaling: each step
/// solves the first-order program within the trust radius, keeps the step when
/// the true scaled length decreases and widens the radius, else narrows it.
///
/// # Errors
/// Fails when a linear program cannot be solved.
pub fn descend(
    path: &Polyline,
    forest: &Triangle,
    settings: DescentSettings,
) -> Result<Descent, LocalError> {
    let mut current = path.scaled(escape_scale(path, forest));
    let mut length = current.length();
    let mut radius = settings.radius;
    let mut steps = 0;
    while steps < settings.iterations && radius >= settings.smallest_radius {
        steps += 1;
        let step = match steepest_step(&current, forest, settings.band, radius) {
            Ok(step) => step,
            Err(LocalError::NoTightRotation) => break,
            Err(error) => return Err(error),
        };
        let moved = current.displaced(&step.direction, 1.0);
        let moved = moved.scaled(escape_scale(&moved, forest));
        if moved.length() < length - MIN_DECREASE {
            current = moved;
            length = current.length();
            radius = (2.0 * radius).min(settings.radius);
        } else {
            radius /= 4.0;
        }
    }
    Ok(Descent {
        path: current,
        scaled_length: length,
        steps,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::worst_case::escape_scale;

    const TOLERANCE: f64 = 1e-9;

    fn path(waypoints: &[(f64, f64)]) -> Polyline {
        let points: Vec<Point> = waypoints.iter().map(|&(x, y)| Point::new(x, y)).collect();
        Polyline::from_origin(&points).expect("test waypoints are valid")
    }

    fn tight_generic_path(forest: &Triangle) -> Polyline {
        let waypoints = [(0.7, 0.1), (0.9, 0.8), (0.2, 1.1)];
        let scale = escape_scale(&path(&waypoints), forest);
        let scaled: Vec<(f64, f64)> = waypoints
            .iter()
            .map(|&(x, y)| (scale * x, scale * y))
            .collect();
        path(&scaled)
    }

    #[test]
    fn scaled_length_of_gibbs_path_is_two() {
        let length = scaled_length(&Polyline::gibbs_conjecture(), &Triangle::gibbs_80_80_20());

        assert!((length - 2.0).abs() < 1e-9, "length {length}");
    }

    #[test]
    fn scaled_length_does_not_depend_on_the_size_of_the_path() {
        let forest = Triangle::gibbs_80_80_20();

        let small = scaled_length(&path(&[(0.7, 0.1), (0.9, 0.8)]), &forest);
        let large = scaled_length(&path(&[(2.1, 0.3), (2.7, 2.4)]), &forest);

        assert!((small - large).abs() < 1e-12, "{small} vs {large}");
    }

    #[test]
    fn a_generic_tight_path_has_a_descent_direction() {
        let forest = Triangle::gibbs_80_80_20();

        let order = first_order(&tight_generic_path(&forest), &forest, TOLERANCE)
            .expect("a tight path has tight rotations");

        assert!(order.slope < -1e-6, "slope {}", order.slope);
    }

    #[test]
    fn predicted_slope_at_gibbs_matches_finite_differences_along_its_direction() {
        let forest = Triangle::gibbs_80_80_20();
        let gibbs = Polyline::gibbs_conjecture();
        let order = first_order(&gibbs, &forest, TOLERANCE).expect("Gibbs' path is tight");
        let step = 1e-7;

        let moved = scaled_length(&gibbs.displaced(&order.direction, step), &forest);

        let observed_slope = (moved - scaled_length(&gibbs, &forest)) / step;
        assert!(
            (observed_slope - order.slope).abs() < 1e-4,
            "{observed_slope} vs {}",
            order.slope
        );
    }

    #[test]
    fn descent_shortens_a_generic_tight_path() {
        let forest = Triangle::gibbs_80_80_20();
        let tight = tight_generic_path(&forest);

        let descent = descend(&tight, &forest, DescentSettings::default()).expect("descent runs");

        assert!(
            descent.scaled_length < scaled_length(&tight, &forest) - 1e-3,
            "{} from {}",
            descent.scaled_length,
            scaled_length(&tight, &forest)
        );
    }

    #[test]
    fn descent_result_matches_its_path() {
        let forest = Triangle::gibbs_80_80_20();

        let descent = descend(
            &tight_generic_path(&forest),
            &forest,
            DescentSettings::default(),
        )
        .expect("descent runs");

        assert!((scaled_length(&descent.path, &forest) - descent.scaled_length).abs() < 1e-12);
    }

    #[test]
    fn moving_along_the_descent_direction_shortens_the_scaled_path() {
        let forest = Triangle::gibbs_80_80_20();
        let tight = tight_generic_path(&forest);
        let order = first_order(&tight, &forest, TOLERANCE).expect("tight rotations exist");
        let step = 1e-6;

        let moved = scaled_length(&tight.displaced(&order.direction, step), &forest);

        let observed_slope = (moved - scaled_length(&tight, &forest)) / step;
        assert!(
            observed_slope < order.slope / 2.0,
            "{observed_slope} vs {}",
            order.slope
        );
    }
}
