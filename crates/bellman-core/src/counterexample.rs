//! Numerical search for a short polyline that escapes from every placement.
//!
//! A polyline of fixed total length is parametrised by its segment weights and
//! turning angles; Nelder–Mead maximises its exact worst-case margin from many
//! random starts. A positive margin below length 2 would refute Gibbs'
//! conjecture.

use rayon::prelude::*;

use crate::geometry::{Point, Triangle};
use crate::path::Polyline;
use crate::worst_case::{WorstCase, worst_case};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SearchConfig {
    pub segments: usize,
    pub length: f64,
    pub restarts: usize,
    /// Nelder–Mead iterations per refinement round.
    pub iterations: usize,
    pub seed: u64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Candidate {
    pub path: Polyline,
    pub worst: WorstCase,
}

/// Simplex sizes of the successive refinement rounds of one restart.
const ROUND_STEPS: [f64; 4] = [0.5, 0.1, 0.02, 0.004];

/// Deterministic SplitMix64 generator, enough for random starts.
struct SplitMix(u64);

impl SplitMix {
    fn next_unit(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut mixed = self.0;
        mixed = (mixed ^ (mixed >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        mixed ^= mixed >> 31;
        (mixed >> 11) as f64 / (1u64 << 53) as f64
    }
}

/// Polyline of total length `length`: `segments` squared weights set the segment
/// lengths, the remaining parameters are the turns between consecutive segments.
fn polyline(parameters: &[f64], segments: usize, length: f64) -> Polyline {
    let (weights, turns) = parameters.split_at(segments);
    let total_weight: f64 = weights.iter().map(|weight| weight * weight).sum();
    let mut heading = 0.0;
    let mut position = Point::ORIGIN;
    let waypoints: Vec<Point> = weights
        .iter()
        .enumerate()
        .map(|(index, weight)| {
            if index > 0 {
                heading += turns[index - 1];
            }
            let share = if total_weight > 0.0 {
                weight * weight / total_weight
            } else {
                1.0 / segments as f64
            };
            position = position + Point::new(1.0, 0.0).rotated(heading).scaled(share * length);
            position
        })
        .collect();
    Polyline::from_origin(&waypoints).expect("generated waypoints are finite and non-empty")
}

/// Minimises `cost` from `start` with a simplex of size `step`.
fn nelder_mead(
    cost: &dyn Fn(&[f64]) -> f64,
    start: &[f64],
    step: f64,
    iterations: usize,
) -> Vec<f64> {
    let dimension = start.len();
    let mut simplex: Vec<(Vec<f64>, f64)> = (0..=dimension)
        .map(|axis| {
            let mut vertex = start.to_vec();
            if axis < dimension {
                vertex[axis] += step;
            }
            let value = cost(&vertex);
            (vertex, value)
        })
        .collect();
    let along = |from: &[f64], to: &[f64], factor: f64| -> Vec<f64> {
        from.iter()
            .zip(to)
            .map(|(origin, target)| origin + factor * (target - origin))
            .collect()
    };
    for _ in 0..iterations {
        simplex.sort_by(|left, right| left.1.total_cmp(&right.1));
        let (worst_vertex, worst_value) = simplex[dimension].clone();
        let centroid: Vec<f64> = (0..dimension)
            .map(|axis| {
                simplex[..dimension]
                    .iter()
                    .map(|(vertex, _)| vertex[axis])
                    .sum::<f64>()
                    / dimension as f64
            })
            .collect();
        let reflected = along(&centroid, &worst_vertex, -1.0);
        let reflected_value = cost(&reflected);
        if reflected_value < simplex[0].1 {
            let expanded = along(&centroid, &worst_vertex, -2.0);
            let expanded_value = cost(&expanded);
            simplex[dimension] = if expanded_value < reflected_value {
                (expanded, expanded_value)
            } else {
                (reflected, reflected_value)
            };
        } else if reflected_value < simplex[dimension - 1].1 {
            simplex[dimension] = (reflected, reflected_value);
        } else {
            let contracted = along(&centroid, &worst_vertex, 0.5);
            let contracted_value = cost(&contracted);
            if contracted_value < worst_value {
                simplex[dimension] = (contracted, contracted_value);
            } else {
                let best = simplex[0].0.clone();
                for (vertex, value) in &mut simplex[1..] {
                    *vertex = along(&best, vertex, 0.5);
                    *value = cost(vertex);
                }
            }
        }
    }
    simplex
        .into_iter()
        .min_by(|left, right| left.1.total_cmp(&right.1))
        .map(|(vertex, _)| vertex)
        .unwrap_or_else(|| start.to_vec())
}

fn restart(forest: &Triangle, config: &SearchConfig, seed: u64) -> Candidate {
    let mut random = SplitMix(seed);
    let segments = config.segments.max(1);
    let mut parameters: Vec<f64> = (0..2 * segments - 1)
        .map(|index| {
            if index < segments {
                0.2 + random.next_unit()
            } else {
                (random.next_unit() - 0.5) * std::f64::consts::TAU
            }
        })
        .collect();
    let cost = |parameters: &[f64]| {
        -worst_case(&polyline(parameters, segments, config.length), forest).margin
    };
    for step in ROUND_STEPS {
        parameters = nelder_mead(&cost, &parameters, step, config.iterations);
    }
    let path = polyline(&parameters, segments, config.length);
    let worst = worst_case(&path, forest);
    Candidate { path, worst }
}

/// Best polyline found over `config.restarts` independent random starts.
#[must_use]
pub fn search(forest: &Triangle, config: &SearchConfig) -> Candidate {
    (0..config.restarts.max(1) as u64)
        .into_par_iter()
        .map(|index| {
            restart(
                forest,
                config,
                config.seed.wrapping_add(index.wrapping_mul(0x2545_F491)),
            )
        })
        .max_by(|left, right| left.worst.margin.total_cmp(&right.worst.margin))
        .expect("at least one restart runs")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn config(segments: usize, length: f64) -> SearchConfig {
        SearchConfig {
            segments,
            length,
            restarts: 16,
            iterations: 300,
            seed: 7,
        }
    }

    #[test]
    fn keeps_the_requested_length() {
        let found = search(&Triangle::gibbs_80_80_20(), &config(3, 1.9));

        assert!((found.path.length() - 1.9).abs() < 1e-9);
    }

    #[test]
    fn finds_an_escape_path_of_length_two_with_two_segments() {
        let found = search(&Triangle::gibbs_80_80_20(), &config(2, 2.0));

        assert!(found.worst.margin > -1e-4, "margin {}", found.worst.margin);
    }

    #[test]
    fn is_deterministic_for_a_given_seed() {
        let forest = Triangle::gibbs_80_80_20();

        let first = search(&forest, &config(2, 1.5));
        let second = search(&forest, &config(2, 1.5));

        assert_eq!(first, second);
    }
}
