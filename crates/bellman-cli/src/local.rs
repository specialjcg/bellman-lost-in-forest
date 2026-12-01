//! Local analysis of Gibbs' path: first-order optimality and sampled perturbations.

use std::num::NonZeroUsize;

use anyhow::{Context, Result};
use bellman_core::geometry::{Point, Triangle};
use bellman_core::local_optimality::{DescentSettings, descend, first_order, scaled_length};
use bellman_core::path::Polyline;
use rayon::prelude::*;

/// Perturbation sizes sampled, largest first.
const STEPS: [f64; 4] = [1e-2, 1e-3, 1e-4, 1e-5];
/// Sizes of the perturbations descents start from.
const DESCENT_STARTS: [f64; 3] = [1e-1, 1e-2, 1e-3];
/// Below Gibbs' length by more than this counts as shorter.
const SHORTER_THAN_GIBBS: f64 = 1e-9;
/// Rotations tried when matching a path to Gibbs', before refinement.
const ORBIT_ROTATIONS: u32 = 3_600;
/// Golden-section refinements of the best rotation.
const ORBIT_REFINEMENTS: usize = 60;

pub struct LocalRequest {
    pub pieces: usize,
    pub samples: usize,
    pub seed: u64,
    pub tolerance: f64,
    pub descents: usize,
}

/// SplitMix64: a reproducible stream of directions without a dependency.
struct Directions {
    state: u64,
}

impl Directions {
    fn next_unit(&mut self) -> f64 {
        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut mixed = self.state;
        mixed = (mixed ^ (mixed >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        mixed ^= mixed >> 31;
        let fraction = (mixed >> 11) as f64 / (1u64 << 53) as f64;
        2.0 * fraction - 1.0
    }

    fn direction(&mut self, vertex_count: usize) -> Vec<Point> {
        (0..vertex_count)
            .map(|_| Point::new(self.next_unit(), self.next_unit()))
            .collect()
    }
}

pub fn gibbs_local(request: &LocalRequest) -> Result<()> {
    let forest = Triangle::gibbs_80_80_20();
    let pieces = NonZeroUsize::new(request.pieces).context("--pieces must be positive")?;
    let gibbs = Polyline::gibbs_conjecture().subdivided(pieces);
    let base = scaled_length(&gibbs, &forest);
    println!(
        "gibbs path, {} vertices, scaled length {base:.12}",
        gibbs.vertices().len()
    );
    let order = first_order(&gibbs, &forest, request.tolerance)?;
    println!("tight rotations and dual weights:");
    for (rotation, weight) in &order.weights {
        println!("  {:8.3}°  {weight:.6}", rotation.to_degrees());
    }
    println!("first-order slope {:.3e}", order.slope);
    if order.slope < 0.0 {
        let moved = scaled_length(&gibbs.displaced(&order.direction, STEPS[2]), &forest);
        println!(
            "descent direction: step {} gives scaled length {moved:.12} ({:+.3e})",
            STEPS[2],
            moved - base
        );
    }
    sample_perturbations(&gibbs, &forest, base, request);
    descend_from_perturbations(&gibbs, &forest, request)
}

/// Trust-region descents from random perturbations of each size: a local
/// minimum brings them all back to its own length.
fn descend_from_perturbations(
    gibbs: &Polyline,
    forest: &Triangle,
    request: &LocalRequest,
) -> Result<()> {
    let mut directions = Directions {
        state: request.seed ^ 0xD1B5_4A32_D192_ED03,
    };
    let free_vertices = gibbs.vertices().len() - 1;
    println!(
        "start      start length    lowest end     highest end    shorter  mean steps  farthest from Gibbs"
    );
    for size in DESCENT_STARTS {
        let starts: Vec<Polyline> = (0..request.descents)
            .map(|_| gibbs.displaced(&directions.direction(free_vertices), size))
            .collect();
        let ends = starts
            .par_iter()
            .map(|start| descend(start, forest, DescentSettings::default()))
            .collect::<Result<Vec<_>, _>>()?;
        let start_lowest = starts
            .iter()
            .map(|start| scaled_length(start, forest))
            .fold(f64::INFINITY, f64::min);
        let lowest = ends
            .iter()
            .map(|end| end.scaled_length)
            .fold(f64::INFINITY, f64::min);
        let highest = ends
            .iter()
            .map(|end| end.scaled_length)
            .fold(f64::NEG_INFINITY, f64::max);
        let shorter = ends
            .iter()
            .filter(|end| end.scaled_length < 2.0 - SHORTER_THAN_GIBBS)
            .count();
        let mean_steps = ends.iter().map(|end| end.steps).sum::<usize>() as f64 / ends.len() as f64;
        let farthest = ends
            .par_iter()
            .filter(|end| end.scaled_length < 2.0 + SHORTER_THAN_GIBBS)
            .map(|end| distance_to_gibbs_orbit(&end.path))
            .reduce(|| 0.0, f64::max);
        println!(
            "{size:.0e}  {start_lowest:.12}  {lowest:.12}  {highest:.12}  {shorter}/{}  {mean_steps:.0}  {farthest:.2e}",
            ends.len()
        );
    }
    Ok(())
}

/// How far `path` lies from the nearest rotation of Gibbs' path or of its
/// mirror image: the largest distance from one of its vertices to that trace.
fn distance_to_gibbs_orbit(path: &Polyline) -> f64 {
    let gibbs = Polyline::gibbs_conjecture();
    let mirrored: Vec<Point> = gibbs
        .vertices()
        .iter()
        .map(|vertex| Point::new(vertex.x, -vertex.y))
        .collect();
    [gibbs.vertices().to_vec(), mirrored]
        .iter()
        .map(|trace| closest_rotation_distance(path.vertices(), trace))
        .fold(f64::INFINITY, f64::min)
}

fn closest_rotation_distance(vertices: &[Point], trace: &[Point]) -> f64 {
    let distance_at = |rotation: f64| {
        let turned: Vec<Point> = trace
            .iter()
            .map(|vertex| vertex.rotated(rotation))
            .collect();
        vertices
            .iter()
            .map(|vertex| distance_to_trace(*vertex, &turned))
            .fold(0.0, f64::max)
    };
    let step = std::f64::consts::TAU / f64::from(ORBIT_ROTATIONS);
    let coarse = (0..ORBIT_ROTATIONS)
        .map(|index| step * f64::from(index))
        .min_by(|left, right| distance_at(*left).total_cmp(&distance_at(*right)))
        .unwrap_or(0.0);
    let (mut low, mut high) = (coarse - step, coarse + step);
    let ratio = (5f64.sqrt() - 1.0) / 2.0;
    for _ in 0..ORBIT_REFINEMENTS {
        let left = high - ratio * (high - low);
        let right = low + ratio * (high - low);
        if distance_at(left) < distance_at(right) {
            high = right;
        } else {
            low = left;
        }
    }
    distance_at((low + high) / 2.0)
}

fn distance_to_trace(point: Point, trace: &[Point]) -> f64 {
    trace
        .windows(2)
        .map(|segment| {
            let along = segment[1] - segment[0];
            let share = ((point - segment[0]).dot(along) / along.dot(along)).clamp(0.0, 1.0);
            (point - (segment[0] + along.scaled(share))).norm()
        })
        .fold(f64::INFINITY, f64::min)
}

/// Smallest change of the scaled length over random perturbations of each
/// size, compared with the size and its square.
fn sample_perturbations(gibbs: &Polyline, forest: &Triangle, base: f64, request: &LocalRequest) {
    let mut directions = Directions {
        state: request.seed,
    };
    let free_vertices = gibbs.vertices().len() - 1;
    let sampled: Vec<Vec<Point>> = (0..request.samples)
        .map(|_| directions.direction(free_vertices))
        .collect();
    println!("step       min change     min/step      min/step²   shorter");
    for step in STEPS {
        let changes: Vec<f64> = sampled
            .iter()
            .map(|direction| scaled_length(&gibbs.displaced(direction, step), forest) - base)
            .collect();
        let smallest = changes.iter().copied().fold(f64::INFINITY, f64::min);
        let shorter = changes.iter().filter(|&&change| change < 0.0).count();
        println!(
            "{step:.0e}  {smallest:+.3e}  {:+.3e}  {:+.3e}  {shorter}/{}",
            smallest / step,
            smallest / (step * step),
            request.samples
        );
    }
}
