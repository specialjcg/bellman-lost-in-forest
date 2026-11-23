//! Proof of a lower bound, replayed node by node in the hiker's frame: the
//! forests laid around the start, the shortest path leaving them in order,
//! and the dual certificate that no shorter path can do it.

use bellman_core::escape::placement_grid;
use bellman_core::geometry::Point;
use bellman_core::lower_bound::exact::{
    ExactForest, ExactPlacement, Rational, rational_below, rational_multipliers,
};
use bellman_core::lower_bound::ordered::{OrderedError, solve_ordered};
use bellman_core::lower_bound::proof::{
    ProofLimits, ProofTree, ProveOutcome, Step, Visit, prove, verify,
};
use num_traits::ToPrimitive;
use rayon::prelude::*;
use serde::Serialize;
use thiserror::Error;

/// Placement grid the proof draws from, as in the command-line default.
const GRID_POSITIONS: u32 = 6;
const GRID_ANGLES: u32 = 36;
const LIMITS: ProofLimits = ProofLimits {
    node_budget: 20_000,
    branching_candidates: 3,
};
/// Denominator of the target bound.
const TARGET_DENOMINATOR: i64 = 1_000;
/// Largest target the app proves: beyond, the tree grows too large to replay.
pub const MAX_TARGET: f64 = 0.95;

/// One forest laid around the hiker, and the edge the path must leave it by.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct PlacedForest {
    pub outline: [[f64; 2]; 3],
    pub edge: usize,
}

/// One node of the proof tree, ready to draw.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NodeView {
    /// Forests to leave, in the order the path must leave them.
    pub forests: Vec<PlacedForest>,
    /// Shortest path leaving them in order, origin excluded.
    pub waypoints: Vec<[f64; 2]>,
    /// Suffix sums `Σ_{j≥k} λ_j n_j` of the certificate, one per step, norm ≤ 1.
    pub directions: Vec<[f64; 2]>,
    /// Length the certificate proves for this node.
    pub bound: f64,
    pub is_closed: bool,
    /// Forest the path never leaves, on which a branching node splits.
    pub trapped: Option<[[f64; 2]; 3]>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProofReplay {
    pub target: f64,
    pub placements_used: usize,
    pub placement_count: usize,
    pub nodes: Vec<NodeView>,
}

#[derive(Debug, Error)]
pub enum LowerBoundError {
    #[error("la cible doit être comprise entre 0 et {MAX_TARGET}, reçu {0}")]
    TargetOutOfRange(f64),
    #[error("un chemin plus court que la cible sort de toutes les forêts posées")]
    Escaped,
    #[error("arbre trop grand pour être rejoué")]
    TooLarge,
    #[error("vérification exacte échouée : {0}")]
    Verification(String),
    #[error(transparent)]
    Solver(#[from] OrderedError),
}

/// Proves that every plan escaping the grid placements is at least `target`
/// long, checks the proof exactly and lays out each node.
///
/// # Errors
/// Fails on a target out of range, when the grid cannot prove it, or when a
/// sub-problem cannot be solved.
pub fn proof_replay(target: f64) -> Result<ProofReplay, LowerBoundError> {
    if !(0.0..=MAX_TARGET).contains(&target) {
        return Err(LowerBoundError::TargetOutOfRange(target));
    }
    let forest = ExactForest::below_gibbs();
    let placements: Vec<ExactPlacement> =
        placement_grid(&forest.triangle(), GRID_POSITIONS, GRID_ANGLES)
            .into_iter()
            .map(|placement| ExactPlacement::approximating(placement, &forest))
            .collect();
    let exact_target = rational_below(target, TARGET_DENOMINATOR);
    let tree = match prove(&forest, placements, &exact_target, LIMITS)? {
        ProveOutcome::Proved(tree) => tree,
        ProveOutcome::Escaped { .. } => return Err(LowerBoundError::Escaped),
        ProveOutcome::BudgetExhausted => return Err(LowerBoundError::TooLarge),
    };
    verify(&tree).map_err(|error| LowerBoundError::Verification(error.to_string()))?;
    let nodes = tree
        .nodes
        .par_iter()
        .map(|node| node_view(&tree, &node.visits, &node.step))
        .collect::<Result<Vec<_>, _>>()?;
    Ok(ProofReplay {
        target,
        placements_used: used_placement_count(&tree),
        placement_count: tree.placements.len(),
        nodes,
    })
}

fn used_placement_count(tree: &ProofTree) -> usize {
    let mut used: Vec<usize> = tree
        .nodes
        .iter()
        .filter_map(|node| match node.step {
            Step::Branch { placement } => Some(placement),
            Step::Closed { .. } => None,
        })
        .collect();
    used.sort_unstable();
    used.dedup();
    used.len()
}

/// The forest's corners seen from the hiker laid at `placement`.
fn outline_in_hiker_frame(tree: &ProofTree, placement: &ExactPlacement) -> [[f64; 2]; 3] {
    let placement = placement.to_float();
    tree.forest.triangle().vertices().map(|vertex| {
        let seen = (vertex - placement.start).rotated(-placement.rotation);
        [seen.x, seen.y]
    })
}

fn node_view(tree: &ProofTree, visits: &[Visit], step: &Step) -> Result<NodeView, OrderedError> {
    let exact_half_planes: Vec<_> = visits
        .iter()
        .map(|visit| {
            tree.placements[visit.placement].exit_half_planes(&tree.forest)[visit.edge].clone()
        })
        .collect();
    let float_half_planes: Vec<_> = exact_half_planes
        .iter()
        .map(|half_plane| half_plane.to_float())
        .collect();
    let solution = solve_ordered(&float_half_planes)?;
    let multipliers: Vec<Rational> = match step {
        Step::Closed { multipliers } => multipliers.clone(),
        Step::Branch { .. } => rational_multipliers(&exact_half_planes, &solution.multipliers),
    };
    let weighted: Vec<Point> = exact_half_planes
        .iter()
        .zip(&multipliers)
        .map(|(half_plane, multiplier)| {
            half_plane
                .normal
                .to_point()
                .scaled(multiplier.to_f64().unwrap_or(0.0))
        })
        .collect();
    let mut directions: Vec<[f64; 2]> = weighted
        .iter()
        .rev()
        .scan(Point::ORIGIN, |suffix_sum, vector| {
            *suffix_sum = *suffix_sum + *vector;
            Some([suffix_sum.x, suffix_sum.y])
        })
        .collect();
    directions.reverse();
    let bound = exact_half_planes
        .iter()
        .zip(&multipliers)
        .map(|(half_plane, multiplier)| (multiplier * &half_plane.offset).to_f64().unwrap_or(0.0))
        .sum();
    Ok(NodeView {
        forests: visits
            .iter()
            .map(|visit| PlacedForest {
                outline: outline_in_hiker_frame(tree, &tree.placements[visit.placement]),
                edge: visit.edge,
            })
            .collect(),
        waypoints: solution
            .waypoints
            .iter()
            .map(|point| [point.x, point.y])
            .collect(),
        directions,
        bound,
        is_closed: matches!(step, Step::Closed { .. }),
        trapped: match step {
            Step::Branch { placement } => {
                Some(outline_in_hiker_frame(tree, &tree.placements[*placement]))
            }
            Step::Closed { .. } => None,
        },
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn contains(outline: &[[f64; 2]; 3], point: [f64; 2]) -> bool {
        (0..3).all(|index| {
            let [start_x, start_y] = outline[index];
            let [end_x, end_y] = outline[(index + 1) % 3];
            (end_x - start_x) * (point[1] - start_y) - (end_y - start_y) * (point[0] - start_x)
                >= -1e-9
        })
    }

    #[test]
    fn target_out_of_range_is_refused() {
        assert!(matches!(
            proof_replay(1.5),
            Err(LowerBoundError::TargetOutOfRange(_))
        ));
        assert!(matches!(
            proof_replay(-0.1),
            Err(LowerBoundError::TargetOutOfRange(_))
        ));
    }

    #[test]
    fn root_has_no_forest_and_proves_nothing() {
        let replay = proof_replay(0.5).expect("provable");

        let root = &replay.nodes[0];

        assert!(root.forests.is_empty() && root.waypoints.is_empty());
        assert!(root.bound.abs() < 1e-12);
        assert!(root.trapped.is_some());
    }

    #[test]
    fn closed_nodes_reach_the_target() {
        let replay = proof_replay(0.5).expect("provable");

        assert!(
            replay
                .nodes
                .iter()
                .filter(|node| node.is_closed)
                .all(|node| node.bound >= 0.5 - 1e-9)
        );
    }

    #[test]
    fn every_laid_forest_surrounds_the_hiker() {
        let replay = proof_replay(0.5).expect("provable");

        assert!(
            replay
                .nodes
                .iter()
                .flat_map(|node| &node.forests)
                .all(|forest| contains(&forest.outline, [0.0, 0.0]))
        );
    }

    #[test]
    fn each_step_has_a_direction_of_norm_at_most_one() {
        let replay = proof_replay(0.5).expect("provable");

        for node in &replay.nodes {
            assert_eq!(node.directions.len(), node.waypoints.len());
            assert_eq!(node.forests.len(), node.waypoints.len());
            assert!(
                node.directions
                    .iter()
                    .all(|[x, y]| x.hypot(*y) <= 1.0 + 1e-9)
            );
        }
    }

    #[test]
    fn branching_nodes_name_a_forest_the_path_stays_in() {
        let replay = proof_replay(0.5).expect("provable");

        let branching = replay.nodes.iter().filter(|node| !node.is_closed);

        for node in branching {
            let trapped = node.trapped.expect("a branching node has a trapped forest");
            let inside = std::iter::once([0.0, 0.0])
                .chain(node.waypoints.iter().copied())
                .all(|point| contains(&trapped, point));
            assert!(inside);
        }
    }

    #[test]
    fn placement_counts_are_reported() {
        let replay = proof_replay(0.5).expect("provable");

        assert!(replay.placements_used >= 1);
        assert!(replay.placements_used <= replay.placement_count);
    }
}
