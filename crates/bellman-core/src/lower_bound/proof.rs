//! Proof trees: a lower bound a checker can re-verify in exact arithmetic.
//!
//! A node is an ordered list of visits `(placement, exit edge)`: the path must
//! leave those placed forests through those edges, in that order. A node is
//! either closed, by a dual certificate reaching the target, or branches on a
//! placement: every insertion of that placement, at every position with every
//! edge, is again a node. A path escaping every placement leaves the branching
//! one at some time through some edge, so it follows one of the children; by
//! induction it reaches a closed node, hence it is at least the target long.
//!
//! Unlike the best-first [`search`](super::search), the search here closes a
//! node as soon as it reaches the target and branches on the placement that
//! closes the most children, keeping the tree small.

use std::collections::{HashMap, HashSet};

use rayon::prelude::*;
use thiserror::Error;

use crate::geometry::{HalfPlane, Point};
use crate::lower_bound::exact::{
    ExactForest, ExactHalfPlane, ExactPlacement, Rational, certificate_holds, rational_multipliers,
};
use crate::lower_bound::ordered::{OrderedError, OrderedSolution, solve_ordered};

/// Number of exit edges of the triangle.
pub const EDGE_COUNT: usize = 3;

/// Escape `placement` through `edge` (0 base, 1 right side, 2 left side).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Visit {
    pub placement: usize,
    pub edge: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Step {
    /// Multipliers of a dual certificate reaching the target.
    Closed { multipliers: Vec<Rational> },
    /// Every insertion of this placement is another node.
    Branch { placement: usize },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProofNode {
    pub visits: Vec<Visit>,
    pub step: Step,
}

/// Every plan escaping all `placements` of `forest` is at least `target` long.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProofTree {
    pub forest: ExactForest,
    pub placements: Vec<ExactPlacement>,
    pub target: Rational,
    pub nodes: Vec<ProofNode>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ProveOutcome {
    Proved(ProofTree),
    /// A path shorter than the target escapes every placement: the target
    /// cannot be proved with these placements.
    Escaped {
        waypoints: Vec<Point>,
    },
    BudgetExhausted,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ProofLimits {
    /// Maximum number of nodes in the tree.
    pub node_budget: usize,
    /// Most trapped placements tried as branching candidates at each node.
    pub branching_candidates: usize,
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum ProofError {
    #[error("placement {0} is not a rational unit placement inside the forest")]
    InvalidPlacement(usize),
    #[error("visit {visit:?} of node {node} refers to no placement or edge")]
    InvalidVisit { node: usize, visit: Visit },
    #[error("node {0} repeats the visits of an earlier node")]
    DuplicateNode(usize),
    #[error("the tree has no root node with no visits")]
    MissingRoot,
    #[error("certificate of node {0} does not reach the target")]
    WeakCertificate(usize),
    #[error("node {node} branches but its child {child:?} is missing")]
    MissingChild { node: usize, child: Vec<Visit> },
}

/// Every insertion of `placement` into `visits`, position by position.
fn insertions(visits: &[Visit], placement: usize) -> impl Iterator<Item = Vec<Visit>> + '_ {
    (0..=visits.len()).flat_map(move |position| {
        (0..EDGE_COUNT).map(move |edge| {
            let mut child = visits.to_vec();
            child.insert(position, Visit { placement, edge });
            child
        })
    })
}

fn half_planes_of(exits: &[[ExactHalfPlane; 3]], visits: &[Visit]) -> Vec<ExactHalfPlane> {
    visits
        .iter()
        .map(|visit| exits[visit.placement][visit.edge].clone())
        .collect()
}

/// Checks the tree in exact rational arithmetic.
///
/// # Errors
/// Names the first placement, node or child that breaks the proof.
pub fn verify(tree: &ProofTree) -> Result<(), ProofError> {
    if let Some(invalid) = tree
        .placements
        .iter()
        .position(|placement| !placement.is_valid(&tree.forest))
    {
        return Err(ProofError::InvalidPlacement(invalid));
    }
    let exits: Vec<[ExactHalfPlane; 3]> = tree
        .placements
        .iter()
        .map(|placement| placement.exit_half_planes(&tree.forest))
        .collect();
    let mut known: HashMap<&[Visit], usize> = HashMap::with_capacity(tree.nodes.len());
    for (index, node) in tree.nodes.iter().enumerate() {
        if let Some(visit) = node
            .visits
            .iter()
            .find(|visit| visit.placement >= exits.len() || visit.edge >= EDGE_COUNT)
        {
            return Err(ProofError::InvalidVisit {
                node: index,
                visit: *visit,
            });
        }
        if known.insert(&node.visits, index).is_some() {
            return Err(ProofError::DuplicateNode(index));
        }
    }
    if !known.contains_key([].as_slice()) {
        return Err(ProofError::MissingRoot);
    }
    for (index, node) in tree.nodes.iter().enumerate() {
        match &node.step {
            Step::Closed { multipliers } => {
                let half_planes = half_planes_of(&exits, &node.visits);
                if !certificate_holds(&half_planes, multipliers, &tree.target) {
                    return Err(ProofError::WeakCertificate(index));
                }
            }
            Step::Branch { placement } => {
                if *placement >= exits.len() {
                    return Err(ProofError::InvalidPlacement(*placement));
                }
                if let Some(child) = insertions(&node.visits, *placement)
                    .find(|child| !known.contains_key(child.as_slice()))
                {
                    return Err(ProofError::MissingChild { node: index, child });
                }
            }
        }
    }
    Ok(())
}

/// Builds a proof tree that every plan escaping all `placements` is at least
/// `target` long.
///
/// # Errors
/// Fails when a sub-problem cannot be solved.
pub fn prove(
    forest: &ExactForest,
    placements: Vec<ExactPlacement>,
    target: &Rational,
    limits: ProofLimits,
) -> Result<ProveOutcome, OrderedError> {
    let exits: Vec<[ExactHalfPlane; 3]> = placements
        .iter()
        .map(|placement| placement.exit_half_planes(forest))
        .collect();
    let prover = Prover {
        float_exits: exits
            .iter()
            .map(|half_planes| half_planes.clone().map(|half_plane| half_plane.to_float()))
            .collect(),
        exits,
        target,
        limits,
    };
    // Breadth first, a whole level at a time in parallel: a node's step only
    // depends on its visits, so the tree is the same as in any other order.
    let mut evaluated: HashMap<Vec<Visit>, Evaluation> = HashMap::new();
    let mut placed: HashSet<Vec<Visit>> = HashSet::new();
    let mut nodes = Vec::new();
    let mut level = vec![Vec::new()];
    while !level.is_empty() {
        if nodes.len() + level.len() > limits.node_budget {
            return Ok(ProveOutcome::BudgetExhausted);
        }
        let expansions: Vec<Expansion> = level
            .into_par_iter()
            .map(|visits| prover.expand(visits, &evaluated))
            .collect::<Result<_, OrderedError>>()?;
        let mut next_level = Vec::new();
        for expansion in expansions {
            evaluated.extend(expansion.fresh);
            let step = match expansion.outcome {
                NodeOutcome::Closed(multipliers) => Step::Closed { multipliers },
                NodeOutcome::Escaped(waypoints) => return Ok(ProveOutcome::Escaped { waypoints }),
                NodeOutcome::Branch(placement) => {
                    for child in insertions(&expansion.visits, placement) {
                        if placed.insert(child.clone()) {
                            next_level.push(child);
                        }
                    }
                    Step::Branch { placement }
                }
            };
            placed.insert(expansion.visits.clone());
            nodes.push(ProofNode {
                visits: expansion.visits,
                step,
            });
        }
        level = next_level;
    }
    Ok(ProveOutcome::Proved(ProofTree {
        forest: forest.clone(),
        placements,
        target: target.clone(),
        nodes,
    }))
}

enum NodeOutcome {
    Closed(Vec<Rational>),
    Branch(usize),
    Escaped(Vec<Point>),
}

/// What one node becomes, with the evaluations computed on the way.
struct Expansion {
    visits: Vec<Visit>,
    outcome: NodeOutcome,
    fresh: HashMap<Vec<Visit>, Evaluation>,
}

#[derive(Debug, Clone)]
struct Evaluation {
    solution: OrderedSolution,
    /// Exact multipliers when they reach the target.
    multipliers: Option<Vec<Rational>>,
}

/// How promising branching on a placement is, judged on its children.
#[derive(Debug, Clone, Copy, PartialEq)]
struct BranchScore {
    closed_children: usize,
    weakest_bound: f64,
}

impl BranchScore {
    fn of<'evaluation>(children: impl Iterator<Item = &'evaluation Evaluation>) -> Self {
        children.fold(
            Self {
                closed_children: 0,
                weakest_bound: f64::INFINITY,
            },
            |score, child| Self {
                closed_children: score.closed_children + usize::from(child.multipliers.is_some()),
                weakest_bound: score.weakest_bound.min(child.solution.certified_bound),
            },
        )
    }

    /// More closed children first, then the higher weakest bound.
    fn beats(&self, other: &Self) -> bool {
        self.closed_children > other.closed_children
            || (self.closed_children == other.closed_children
                && self.weakest_bound > other.weakest_bound)
    }
}

struct Prover<'target> {
    exits: Vec<[ExactHalfPlane; 3]>,
    float_exits: Vec<[HalfPlane; 3]>,
    target: &'target Rational,
    limits: ProofLimits,
}

impl Prover<'_> {
    fn expand(
        &self,
        visits: Vec<Visit>,
        evaluated: &HashMap<Vec<Visit>, Evaluation>,
    ) -> Result<Expansion, OrderedError> {
        let mut fresh = HashMap::new();
        let evaluation = match evaluated.get(&visits) {
            Some(evaluation) => evaluation.clone(),
            None => evaluate(&self.exits, &self.float_exits, self.target, &visits)?,
        };
        let outcome = match evaluation.multipliers {
            Some(multipliers) => NodeOutcome::Closed(multipliers),
            None => match self.branching_placement(
                &visits,
                &evaluation.solution,
                evaluated,
                &mut fresh,
            )? {
                Some(placement) => NodeOutcome::Branch(placement),
                None => NodeOutcome::Escaped(evaluation.solution.waypoints),
            },
        };
        Ok(Expansion {
            visits,
            outcome,
            fresh,
        })
    }

    /// Among the most trapped placements, the one whose insertions close the
    /// most children, ties broken by the strongest weakest child; `None` when
    /// the node's path escapes every placement. Children evaluated here are
    /// added to `fresh`.
    fn branching_placement(
        &self,
        visits: &[Visit],
        solution: &OrderedSolution,
        evaluated: &HashMap<Vec<Visit>, Evaluation>,
        fresh: &mut HashMap<Vec<Visit>, Evaluation>,
    ) -> Result<Option<usize>, OrderedError> {
        let known = |child: &Vec<Visit>, fresh: &HashMap<Vec<Visit>, Evaluation>| {
            evaluated.contains_key(child) || fresh.contains_key(child)
        };
        let candidates = self.most_trapped(&solution.waypoints);
        let mut best: Option<(usize, BranchScore)> = None;
        for placement in candidates {
            let children: Vec<Vec<Visit>> = insertions(visits, placement)
                .filter(|child| !known(child, fresh))
                .collect();
            let computed: Vec<(Vec<Visit>, Evaluation)> = children
                .into_par_iter()
                .map(|child| {
                    let evaluation = evaluate(&self.exits, &self.float_exits, self.target, &child)?;
                    Ok((child, evaluation))
                })
                .collect::<Result<_, OrderedError>>()?;
            fresh.extend(computed);
            let score = BranchScore::of(
                insertions(visits, placement)
                    .map(|child| evaluated.get(&child).unwrap_or_else(|| &fresh[&child])),
            );
            if best.is_none_or(|(_, best_score)| score.beats(&best_score)) {
                best = Some((placement, score));
            }
        }
        Ok(best.map(|(placement, _)| placement))
    }

    /// Placements the path never leaves, deepest trapped first.
    fn most_trapped(&self, waypoints: &[Point]) -> Vec<usize> {
        let mut trapped: Vec<(usize, f64)> = self
            .float_exits
            .iter()
            .enumerate()
            .map(|(index, half_planes)| (index, deepest_excess(waypoints, half_planes)))
            .filter(|(_, excess)| *excess < 0.0)
            .collect();
        trapped.sort_by(|left, right| left.1.total_cmp(&right.1));
        trapped
            .into_iter()
            .take(self.limits.branching_candidates)
            .map(|(index, _)| index)
            .collect()
    }
}

/// How far the path gets past the edges of one placed forest, at best:
/// negative when every vertex, hence the whole path, stays strictly inside.
fn deepest_excess(waypoints: &[Point], half_planes: &[HalfPlane; 3]) -> f64 {
    std::iter::once(Point::ORIGIN)
        .chain(waypoints.iter().copied())
        .flat_map(|vertex| {
            half_planes
                .iter()
                .map(move |half_plane| vertex.dot(half_plane.normal) - half_plane.offset)
        })
        .fold(f64::NEG_INFINITY, f64::max)
}

fn evaluate(
    exits: &[[ExactHalfPlane; 3]],
    float_exits: &[[HalfPlane; 3]],
    target: &Rational,
    visits: &[Visit],
) -> Result<Evaluation, OrderedError> {
    let float_half_planes: Vec<HalfPlane> = visits
        .iter()
        .map(|visit| float_exits[visit.placement][visit.edge])
        .collect();
    let solution = solve_ordered(&float_half_planes)?;
    let half_planes = half_planes_of(exits, visits);
    let multipliers = rational_multipliers(&half_planes, &solution.multipliers);
    let multipliers = certificate_holds(&half_planes, &multipliers, target).then_some(multipliers);
    Ok(Evaluation {
        solution,
        multipliers,
    })
}

#[cfg(test)]
mod tests {
    use num_bigint::BigInt;

    use super::*;
    use crate::escape::{Placement, placement_grid};
    use crate::lower_bound::exact::rational_below;

    const LIMITS: ProofLimits = ProofLimits {
        node_budget: 20_000,
        branching_candidates: 3,
    };

    fn grid(forest: &ExactForest, positions: u32, angles: u32) -> Vec<ExactPlacement> {
        placement_grid(&forest.triangle(), positions, angles)
            .into_iter()
            .map(|placement| ExactPlacement::approximating(placement, forest))
            .collect()
    }

    fn incenter_placement(forest: &ExactForest) -> ExactPlacement {
        ExactPlacement::approximating(
            Placement {
                start: forest.triangle().incenter(),
                rotation: 0.3,
            },
            forest,
        )
    }

    fn proved(outcome: ProveOutcome) -> ProofTree {
        match outcome {
            ProveOutcome::Proved(tree) => tree,
            other => panic!("expected a proof, got {other:?}"),
        }
    }

    #[test]
    fn zero_target_needs_only_the_root() {
        let forest = ExactForest::below_gibbs();

        let tree = proved(
            prove(
                &forest,
                Vec::new(),
                &Rational::from_integer(BigInt::from(0)),
                LIMITS,
            )
            .expect("solvable"),
        );

        assert_eq!(tree.nodes.len(), 1);
        assert_eq!(verify(&tree), Ok(()));
    }

    #[test]
    fn positive_target_without_placements_escapes() {
        let forest = ExactForest::below_gibbs();

        let outcome =
            prove(&forest, Vec::new(), &rational_below(0.1, 10), LIMITS).expect("solvable");

        assert!(matches!(outcome, ProveOutcome::Escaped { .. }));
    }

    #[test]
    fn incenter_placement_proves_just_below_the_inradius() {
        let forest = ExactForest::below_gibbs();
        let inradius = forest.triangle().inradius();

        let tree = proved(
            prove(
                &forest,
                vec![incenter_placement(&forest)],
                &rational_below(inradius - 1e-6, 1_000_000_000),
                LIMITS,
            )
            .expect("solvable"),
        );

        assert_eq!(tree.nodes.len(), 1 + EDGE_COUNT);
        assert_eq!(verify(&tree), Ok(()));
    }

    #[test]
    fn incenter_placement_cannot_prove_above_the_inradius() {
        let forest = ExactForest::below_gibbs();
        let inradius = forest.triangle().inradius();

        let outcome = prove(
            &forest,
            vec![incenter_placement(&forest)],
            &rational_below(inradius + 1e-3, 1_000_000_000),
            LIMITS,
        )
        .expect("solvable");

        assert!(matches!(outcome, ProveOutcome::Escaped { .. }));
    }

    #[test]
    fn grid_proof_verifies_exactly() {
        let forest = ExactForest::below_gibbs();

        let tree = proved(
            prove(
                &forest,
                grid(&forest, 3, 6),
                &rational_below(0.6, 10),
                LIMITS,
            )
            .expect("solvable"),
        );

        assert_eq!(verify(&tree), Ok(()));
    }

    /// Golden regression on the branching heuristic: on the command-line
    /// default grid it builds exactly this tree; update the count when the
    /// heuristic is deliberately improved.
    #[test]
    fn default_grid_proof_stays_minimal() {
        let forest = ExactForest::below_gibbs();

        let tree = proved(
            prove(
                &forest,
                grid(&forest, 6, 36),
                &rational_below(0.9, 10),
                LIMITS,
            )
            .expect("solvable"),
        );

        assert_eq!(tree.nodes.len(), 274);
    }

    fn score(closed_children: usize, weakest_bound: f64) -> BranchScore {
        BranchScore {
            closed_children,
            weakest_bound,
        }
    }

    #[test]
    fn more_closed_children_beat_a_stronger_weakest_child() {
        assert!(score(3, 0.1).beats(&score(2, 0.9)));
        assert!(!score(2, 0.9).beats(&score(3, 0.1)));
    }

    #[test]
    fn equal_closed_children_are_split_by_the_weakest_child() {
        assert!(score(2, 0.5).beats(&score(2, 0.4)));
        assert!(!score(2, 0.4).beats(&score(2, 0.5)));
    }

    #[test]
    fn an_equal_score_does_not_replace_the_more_trapped_candidate() {
        assert!(!score(2, 0.5).beats(&score(2, 0.5)));
    }

    #[test]
    fn tiny_budget_gives_up() {
        let forest = ExactForest::below_gibbs();
        let tight = ProofLimits {
            node_budget: 1,
            ..LIMITS
        };

        let outcome = prove(
            &forest,
            grid(&forest, 3, 6),
            &rational_below(0.6, 10),
            tight,
        )
        .expect("solvable");

        assert_eq!(outcome, ProveOutcome::BudgetExhausted);
    }

    #[test]
    fn missing_child_is_rejected() {
        let forest = ExactForest::below_gibbs();
        let mut tree = proved(
            prove(
                &forest,
                grid(&forest, 3, 6),
                &rational_below(0.6, 10),
                LIMITS,
            )
            .expect("solvable"),
        );
        let leaf = tree
            .nodes
            .iter()
            .rposition(|node| matches!(node.step, Step::Closed { .. }))
            .expect("a proof has closed nodes");

        tree.nodes.remove(leaf);

        assert!(matches!(
            verify(&tree),
            Err(ProofError::MissingChild { .. })
        ));
    }

    #[test]
    fn weakened_certificate_is_rejected() {
        let forest = ExactForest::below_gibbs();
        let mut tree = proved(
            prove(
                &forest,
                grid(&forest, 3, 6),
                &rational_below(0.6, 10),
                LIMITS,
            )
            .expect("solvable"),
        );
        let leaf = tree
            .nodes
            .iter_mut()
            .find(|node| matches!(node.step, Step::Closed { .. }) && !node.visits.is_empty())
            .expect("a proof has closed nodes");

        leaf.step = Step::Closed {
            multipliers: vec![Rational::from_integer(BigInt::from(0)); leaf.visits.len()],
        };

        assert!(matches!(verify(&tree), Err(ProofError::WeakCertificate(_))));
    }

    #[test]
    fn tree_without_root_is_rejected() {
        let forest = ExactForest::below_gibbs();
        let mut tree = proved(
            prove(
                &forest,
                Vec::new(),
                &Rational::from_integer(BigInt::from(0)),
                LIMITS,
            )
            .expect("solvable"),
        );

        tree.nodes.clear();

        assert_eq!(verify(&tree), Err(ProofError::MissingRoot));
    }

    #[test]
    fn invalid_placement_is_rejected() {
        let forest = ExactForest::below_gibbs();
        let mut tree = proved(
            prove(
                &forest,
                Vec::new(),
                &Rational::from_integer(BigInt::from(0)),
                LIMITS,
            )
            .expect("solvable"),
        );
        let mut outside = incenter_placement(&forest);
        outside.start.y = -Rational::from_integer(BigInt::from(1));

        tree.placements.push(outside);

        assert_eq!(verify(&tree), Err(ProofError::InvalidPlacement(0)));
    }

    #[test]
    fn duplicate_node_is_rejected() {
        let forest = ExactForest::below_gibbs();
        let mut tree = proved(
            prove(
                &forest,
                Vec::new(),
                &Rational::from_integer(BigInt::from(0)),
                LIMITS,
            )
            .expect("solvable"),
        );

        tree.nodes.push(tree.nodes[0].clone());

        assert_eq!(verify(&tree), Err(ProofError::DuplicateNode(1)));
    }

    #[test]
    fn visit_to_unknown_placement_is_rejected() {
        let forest = ExactForest::below_gibbs();
        let mut tree = proved(
            prove(
                &forest,
                Vec::new(),
                &Rational::from_integer(BigInt::from(0)),
                LIMITS,
            )
            .expect("solvable"),
        );

        tree.nodes.push(ProofNode {
            visits: vec![Visit {
                placement: 0,
                edge: 0,
            }],
            step: Step::Closed {
                multipliers: Vec::new(),
            },
        });

        assert!(matches!(
            verify(&tree),
            Err(ProofError::InvalidVisit { node: 1, .. })
        ));
    }
}
