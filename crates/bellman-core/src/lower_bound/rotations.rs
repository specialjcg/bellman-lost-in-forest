//! Lower bounds from whole rotations instead of single placements.
//!
//! A path escapes every translation at rotation `θ` iff
//! `Σ_i ℓ_i h(R₋θ n_i) ≥ 2·area` (see [`crate::worst_case`]). Each support value
//! is reached at some point of the path, so an escaping path visits three
//! contact points `q_{θ,i}` with `Σ_i ℓ_i (R₋θ n_i)·q_{θ,i} ≥ 2·area`. Fixing
//! the order in which contacts are met, the shortest such path is a
//! second-order cone program; branching over orders gives a lower bound.
//!
//! Translations cancel out (`Σ_i ℓ_i n_i = 0`), so the first contact is pinned
//! at the origin. The dual is `max 2·area·Σ_r μ_r` with every suffix sum of the
//! weighted contact vectors of norm at most one.

use std::cmp::Ordering;
use std::collections::BinaryHeap;
use std::f64::consts::TAU;

use clarabel::algebra::CscMatrix;
use clarabel::solver::{
    DefaultSettingsBuilder, DefaultSolver, IPSolver, NonnegativeConeT, SecondOrderConeT,
    SolverStatus, SupportedConeT,
};
use rayon::prelude::*;

use super::ordered::OrderedError;
use crate::geometry::{Point, Triangle};
use crate::path::Polyline;
use crate::worst_case::{WorstCase, margin_at_rotation, trapping_rotations, worst_case};

/// Escape condition at one rotation: `Σ_i contacts[i]·q_i ≥ double_area`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RotationConstraint {
    pub rotation: f64,
    /// `ℓ_i R₋θ n_i`, one per forest edge.
    pub contacts: [Point; 3],
}

impl RotationConstraint {
    #[must_use]
    pub fn new(forest: &Triangle, rotation: f64) -> Self {
        let mut contacts = [Point::ORIGIN; 3];
        for (contact, (length, (normal, _))) in contacts.iter_mut().zip(
            forest
                .side_lengths()
                .into_iter()
                .zip(forest.outward_edge_lines()),
        ) {
            *contact = normal.rotated(-rotation).scaled(length);
        }
        Self { rotation, contacts }
    }
}

/// Twice the area of the forest, the right-hand side of every constraint.
#[must_use]
pub fn double_area(forest: &Triangle) -> f64 {
    forest
        .side_lengths()
        .into_iter()
        .zip(forest.outward_edge_lines())
        .map(|(length, (normal, point_on_line))| length * normal.dot(point_on_line))
        .sum()
}

/// Contact of edge `edge` of constraint `constraint`, as met along the path.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Contact {
    pub constraint: usize,
    pub edge: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub struct RotationSolution {
    /// One point per contact, in path order, the first at the origin.
    pub waypoints: Vec<Point>,
    pub length: f64,
    /// Lower bound proved by the scaled dual multipliers.
    pub certified_bound: f64,
    /// Non-negative dual multiplier of every used constraint, by index.
    pub multipliers: Vec<(usize, f64)>,
}

/// Shortest path meeting `sequence` in order, each constraint fully listed.
///
/// # Errors
/// Fails when the conic solver cannot be set up or does not converge.
pub fn solve_sequence(
    constraints: &[RotationConstraint],
    sequence: &[Contact],
    double_area: f64,
) -> Result<RotationSolution, OrderedError> {
    let used: Vec<usize> = used_constraints(sequence);
    let problem = SequenceProblem::build(constraints, sequence, &used, double_area);
    let settings = DefaultSettingsBuilder::default()
        .verbose(false)
        .build()
        .map_err(|error| OrderedError::Setup(error.to_string()))?;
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
    let waypoints: Vec<Point> = std::iter::once(Point::ORIGIN)
        .chain(
            solution.x[..2 * (sequence.len() - 1)]
                .chunks_exact(2)
                .map(|coordinates| Point::new(coordinates[0], coordinates[1])),
        )
        .collect();
    let multipliers = &solution.z[..used.len()];
    Ok(RotationSolution {
        length: waypoints
            .windows(2)
            .map(|step| (step[1] - step[0]).norm())
            .sum(),
        certified_bound: certify(constraints, sequence, &used, multipliers, double_area),
        waypoints,
        multipliers: used
            .iter()
            .zip(multipliers)
            .map(|(&constraint, &multiplier)| (constraint, multiplier.max(0.0)))
            .collect(),
    })
}

fn used_constraints(sequence: &[Contact]) -> Vec<usize> {
    let mut used: Vec<usize> = sequence.iter().map(|contact| contact.constraint).collect();
    used.sort_unstable();
    used.dedup();
    used
}

/// Bound proved by non-negative multipliers `μ_r`, scaled so that every suffix
/// sum of `μ_r · contacts` along the sequence has norm at most one.
fn certify(
    constraints: &[RotationConstraint],
    sequence: &[Contact],
    used: &[usize],
    multipliers: &[f64],
    double_area: f64,
) -> f64 {
    let weight = |constraint: usize| {
        used.binary_search(&constraint)
            .map_or(0.0, |row| multipliers[row].max(0.0))
    };
    let mut suffix_sum = Point::ORIGIN;
    let mut largest_suffix_norm: f64 = 0.0;
    for contact in sequence.iter().skip(1).rev() {
        let vector = constraints[contact.constraint].contacts[contact.edge];
        suffix_sum = suffix_sum + vector.scaled(weight(contact.constraint));
        largest_suffix_norm = largest_suffix_norm.max(suffix_sum.norm());
    }
    let dual_objective: f64 = used
        .iter()
        .map(|&constraint| weight(constraint))
        .sum::<f64>()
        * double_area;
    dual_objective / largest_suffix_norm.max(f64::MIN_POSITIVE)
}

/// Clarabel form `A x + s = b`, `s ∈ K`, minimise `cᵀx`.
///
/// Variables: `q_2 … q_n` (2 each, `q_1 = 0`), then `t_1 … t_{n−1}`.
/// Rows: one non-negative row per used constraint, then one 3-row cone
/// `(t_k, q_{k+1} − q_k)` per step.
struct SequenceProblem {
    variable_count: usize,
    objective: Vec<f64>,
    constraints: CscMatrix<f64>,
    right_hand_side: Vec<f64>,
    cones: Vec<SupportedConeT<f64>>,
}

impl SequenceProblem {
    fn build(
        constraints: &[RotationConstraint],
        sequence: &[Contact],
        used: &[usize],
        double_area: f64,
    ) -> Self {
        let step_count = sequence.len() - 1;
        let variable_count = 3 * step_count;
        // Point `k` (0-based) lives at columns 2(k−1), 2(k−1)+1; point 0 is pinned.
        let point_column = |point: usize, axis: usize| (point >= 1).then(|| 2 * (point - 1) + axis);
        let length_variable = |step: usize| 2 * step_count + step;
        let mut triplets = Triplets::default();
        for (position, contact) in sequence.iter().enumerate() {
            let row = used
                .binary_search(&contact.constraint)
                .expect("every contact belongs to a used constraint");
            let vector = constraints[contact.constraint].contacts[contact.edge];
            for (axis, component) in [vector.x, vector.y].into_iter().enumerate() {
                if let Some(column) = point_column(position, axis) {
                    triplets.push(row, column, -component);
                }
            }
        }
        let mut right_hand_side = vec![-double_area; used.len()];
        for step in 0..step_count {
            let cone_row = used.len() + 3 * step;
            triplets.push(cone_row, length_variable(step), -1.0);
            for axis in 0..2 {
                if let Some(column) = point_column(step + 1, axis) {
                    triplets.push(cone_row + 1 + axis, column, -1.0);
                }
                if let Some(column) = point_column(step, axis) {
                    triplets.push(cone_row + 1 + axis, column, 1.0);
                }
            }
        }
        right_hand_side.resize(used.len() + 3 * step_count, 0.0);
        let mut objective = vec![0.0; variable_count];
        objective[2 * step_count..].fill(1.0);
        let mut cones = vec![NonnegativeConeT(used.len())];
        cones.extend((0..step_count).map(|_| SecondOrderConeT(3)));
        Self {
            variable_count,
            objective,
            constraints: triplets.into_matrix(used.len() + 3 * step_count, variable_count),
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

/// Whether `sequence` may be the contact order of a standard path, one that is
/// simple and visits the extreme points of its hull: every suffix of such an
/// order covers a cyclic arc of support directions (cyclic bitonicity). Equal
/// directions share a rank, so their contacts may be met in either order.
pub(super) fn is_deque_order(constraints: &[RotationConstraint], sequence: &[Contact]) -> bool {
    let angles: Vec<f64> = sequence
        .iter()
        .map(|contact| {
            let direction = constraints[contact.constraint].contacts[contact.edge];
            direction.y.atan2(direction.x)
        })
        .collect();
    let mut distinct = angles.clone();
    distinct.sort_by(f64::total_cmp);
    distinct.dedup();
    let ranks: Vec<usize> = angles
        .iter()
        .map(|angle| distinct.partition_point(|other| other < angle))
        .collect();
    suffixes_are_arcs(&ranks, distinct.len())
}

/// Whether every suffix of `ranks` covers a cyclic arc of `0..count`.
pub(super) fn suffixes_are_arcs(ranks: &[usize], count: usize) -> bool {
    let mut covered = vec![false; count];
    ranks.iter().rev().all(|&rank| {
        covered[rank] = true;
        is_cyclic_arc(&covered)
    })
}

fn is_cyclic_arc(covered: &[bool]) -> bool {
    let starts = (0..covered.len())
        .filter(|&index| !covered[index] && covered[(index + 1) % covered.len()])
        .count();
    starts <= 1
}

/// Every way to merge the three contacts of `constraint` into `sequence`.
pub(super) fn insertions(sequence: &[Contact], constraint: usize) -> Vec<Vec<Contact>> {
    let mut merged = vec![sequence.to_vec()];
    for edge in 0..3 {
        merged = merged
            .into_iter()
            .flat_map(|partial| {
                (0..=partial.len()).map(move |position| {
                    let mut extended = partial.clone();
                    extended.insert(position, Contact { constraint, edge });
                    extended
                })
            })
            .collect();
    }
    merged
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RotationLimits {
    pub target: f64,
    pub node_budget: usize,
    /// Trapping rotations tried per expansion; the one whose weakest child is
    /// strongest is kept (strong branching).
    pub candidates: usize,
    /// Keep only contact orders a standard path can have ([`is_deque_order`]).
    pub bitonic: bool,
}

/// Minimal angle between two candidate rotations of one expansion.
const CANDIDATE_SEPARATION: f64 = 0.05;

#[derive(Debug, Clone, PartialEq)]
pub enum RotationOutcome {
    /// Every open node reached the target.
    Proved,
    /// An optimal relaxed path escapes every placement: a genuine escape path.
    Escapes(Polyline),
    /// The budget ran out; the bound is the smallest open node bound, whose
    /// relaxed path is given.
    Exhausted(Polyline),
}

#[derive(Debug, Clone, PartialEq)]
pub struct RotationReport {
    pub outcome: RotationOutcome,
    /// Proved lower bound: the smallest bound among open nodes.
    pub bound: f64,
    pub nodes: usize,
    pub rotations: Vec<f64>,
}

/// Children of the root: a path and its reverse have the same length, so
/// edge 0 of the first constraint is met before its edge 2.
pub(super) fn root_sequences(constraint: usize) -> Vec<Vec<Contact>> {
    insertions(&[], constraint)
        .into_iter()
        .filter(|sequence| {
            let position = |edge: usize| sequence.iter().position(|contact| contact.edge == edge);
            position(0) < position(2)
        })
        .collect()
}

/// Edges of the forest swapped by its mirror symmetry, which fixes the base.
const RIGHT_LEG: usize = 1;
const LEFT_LEG: usize = 2;

/// Children of the root of a grid search: mirroring a path maps the grid to
/// itself, keeps the order of contacts and atom 0, and swaps the legs, so
/// the right leg of the first constraint is met before its left leg.
pub(super) fn grid_root_sequences(constraint: usize) -> Vec<Vec<Contact>> {
    insertions(&[], constraint)
        .into_iter()
        .filter(|sequence| {
            let position = |edge: usize| sequence.iter().position(|contact| contact.edge == edge);
            position(RIGHT_LEG) < position(LEFT_LEG)
        })
        .collect()
}

/// Node of the search tree, indexed by creation order (the root is 0).
#[derive(Debug, Clone, PartialEq)]
pub(super) enum SearchNode {
    /// Still open when the search stopped.
    Open,
    /// Children are the insertions of `constraint`, in [`insertions`] order
    /// (filtered by [`root_sequences`] at the root).
    Branch {
        constraint: usize,
        children: Vec<usize>,
    },
    Leaf {
        multipliers: Vec<(usize, f64)>,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub(super) struct RotationTree {
    pub(super) constraints: Vec<RotationConstraint>,
    pub(super) nodes: Vec<SearchNode>,
}

impl RotationTree {
    fn add_open(&mut self) -> usize {
        self.nodes.push(SearchNode::Open);
        self.nodes.len() - 1
    }

    fn close(&mut self, node: Node) {
        self.nodes[node.id] = SearchNode::Leaf {
            multipliers: node.multipliers,
        };
    }
}

struct Node {
    id: usize,
    bound: f64,
    sequence: Vec<Contact>,
    waypoints: Vec<Point>,
    /// Multipliers proving `bound`, possibly inherited from an ancestor.
    multipliers: Vec<(usize, f64)>,
}

impl PartialEq for Node {
    fn eq(&self, other: &Self) -> bool {
        self.bound == other.bound
    }
}

impl Eq for Node {}

impl PartialOrd for Node {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Node {
    /// Reversed, so the binary max-heap pops the smallest bound first.
    fn cmp(&self, other: &Self) -> Ordering {
        other.bound.total_cmp(&self.bound)
    }
}

/// Margin below which the relaxed path is considered trapped somewhere.
const ESCAPE_TOLERANCE: f64 = 1e-9;

fn is_trapped(margin: f64) -> bool {
    margin < -ESCAPE_TOLERANCE
}

/// Best-first branch and bound, each node adding the rotation where its
/// relaxed path is most trapped.
///
/// # Errors
/// Fails when a conic sub-problem cannot be solved.
pub fn search_rotations(
    forest: &Triangle,
    limits: RotationLimits,
) -> Result<RotationReport, OrderedError> {
    run_search(
        forest,
        &|rotation| RotationConstraint::new(forest, rotation),
        limits,
        Branching::Trapping,
    )
    .map(|(report, _)| report)
}

/// Branch and bound restricted to `atoms`: each branch adds the atom where its
/// relaxed path is most trapped, so the bound is the best these rotations give.
///
/// # Errors
/// Fails when a conic sub-problem cannot be solved.
pub fn search_atoms(
    forest: &Triangle,
    atoms: &[f64],
    limits: RotationLimits,
) -> Result<RotationReport, OrderedError> {
    run_search(
        forest,
        &|rotation| RotationConstraint::new(forest, rotation),
        limits,
        Branching::Atoms(atoms),
    )
    .map(|(report, _)| report)
}

/// Every multiple of `2π / count`: invariant under rotation by one step, so a
/// search over it may fix which atom a path meets first.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AtomGrid {
    count: usize,
}

impl AtomGrid {
    /// `None` for an empty grid.
    #[must_use]
    pub fn new(count: usize) -> Option<Self> {
        (count > 0).then_some(Self { count })
    }

    #[must_use]
    pub fn atoms(&self) -> Vec<f64> {
        (0..self.count)
            .map(|index| TAU * index as f64 / self.count as f64)
            .collect()
    }
}

/// [`search_atoms`] over a grid, exploring only contact orders whose first
/// contact is on atom 0: rotating an escaping path by whole steps keeps it
/// escaping the grid, and some rotation moves its first contact onto atom 0.
/// Mirroring then orders the legs of atom 0 (`grid_root_sequences`). This
/// replaces the reversal symmetry `root_sequences` breaks, which is not
/// compatible with fixing the first contact.
///
/// # Errors
/// Fails when a conic sub-problem cannot be solved.
pub fn search_grid(
    forest: &Triangle,
    grid: &AtomGrid,
    limits: RotationLimits,
) -> Result<RotationReport, OrderedError> {
    let atoms = grid.atoms();
    run_search(
        forest,
        &|rotation| RotationConstraint::new(forest, rotation),
        limits,
        Branching::Grid(&atoms),
    )
    .map(|(report, _)| report)
}

/// One round of [`cut_atoms`]: the atoms searched, the report, and the worst
/// rotation of the relaxed path when it escapes the atoms only.
#[derive(Debug, Clone, PartialEq)]
pub struct CuttingRound {
    pub atoms: Vec<f64>,
    pub report: RotationReport,
    /// `None` when the round proved the target, ran out of budget, or found a
    /// path escaping every placement.
    pub worst: Option<WorstCase>,
}

/// Cutting planes over atoms: while the optimal relaxed path escapes the atoms
/// but not the forest, its worst rotation becomes a new atom.
///
/// # Errors
/// Fails when a conic sub-problem cannot be solved.
pub fn cut_atoms(
    forest: &Triangle,
    atoms: &[f64],
    limits: RotationLimits,
    rounds: usize,
) -> Result<Vec<CuttingRound>, OrderedError> {
    let mut history = Vec::with_capacity(rounds);
    let mut current = atoms.to_vec();
    for _ in 0..rounds {
        let report = search_atoms(forest, &current, limits)?;
        let worst = match &report.outcome {
            RotationOutcome::Escapes(path) => {
                Some(worst_case(path, forest)).filter(|case| case.margin < 0.0)
            }
            RotationOutcome::Proved | RotationOutcome::Exhausted(_) => None,
        };
        let next = worst.map(|case| [current.as_slice(), &[case.rotation]].concat());
        history.push(CuttingRound {
            atoms: current,
            report,
            worst,
        });
        match next {
            Some(atoms) => current = atoms,
            None => break,
        }
    }
    Ok(history)
}

/// Rotations a node may branch on.
#[derive(Debug, Clone, Copy)]
pub(super) enum Branching<'a> {
    /// Wherever the relaxed path is most trapped.
    Trapping,
    /// Only these, each at most once along a branch; the first is the root.
    Atoms(&'a [f64]),
    /// Atoms invariant under rotation by `atoms[1] - atoms[0]`, starting at the
    /// root atom: the first contact may be fixed on it.
    Grid(&'a [f64]),
}

impl Branching<'_> {
    fn root(self) -> f64 {
        match self {
            Self::Trapping => 0.0,
            Self::Atoms(atoms) | Self::Grid(atoms) => atoms.first().copied().unwrap_or_default(),
        }
    }

    fn fixes_first_contact(self) -> bool {
        matches!(self, Self::Grid(_))
    }

    /// Up to `count` rotations trapping `path`, most trapped first.
    fn trapping(self, path: &Polyline, forest: &Triangle, used: &[f64], count: usize) -> Vec<f64> {
        match self {
            Self::Trapping => trapping_rotations(path, forest, count, CANDIDATE_SEPARATION)
                .into_iter()
                .filter(|case| is_trapped(case.margin))
                .map(|case| case.rotation)
                .collect(),
            Self::Atoms(atoms) | Self::Grid(atoms) => {
                let mut trapped: Vec<(f64, f64)> = atoms
                    .iter()
                    .filter(|atom| !used.contains(atom))
                    .map(|&atom| (margin_at_rotation(path, forest, atom), atom))
                    .filter(|&(margin, _)| is_trapped(margin))
                    .collect();
                trapped.sort_by(|left, right| left.0.total_cmp(&right.0));
                trapped
                    .into_iter()
                    .take(count)
                    .map(|(_, atom)| atom)
                    .collect()
            }
        }
    }
}

/// Strong branching keeps the rotation whose weakest child is strongest.
fn improves_on(weakest: f64, strongest: Option<f64>) -> bool {
    strongest.is_none_or(|best_weakest| weakest > best_weakest)
}

/// [`search_rotations`] with constraints built by `constraint_at`, also
/// returning the search tree.
pub(super) fn run_search(
    forest: &Triangle,
    constraint_at: &dyn Fn(f64) -> RotationConstraint,
    limits: RotationLimits,
    branching: Branching,
) -> Result<(RotationReport, RotationTree), OrderedError> {
    let double_area = double_area(forest);
    let mut tree = RotationTree {
        constraints: vec![constraint_at(branching.root())],
        nodes: vec![SearchNode::Open],
    };
    let mut open = BinaryHeap::new();
    let mut nodes = 0;
    let mut closed_minimum = f64::INFINITY;
    let mut root_children = Vec::new();
    let roots = if branching.fixes_first_contact() {
        grid_root_sequences(0)
    } else {
        root_sequences(0)
    };
    let pruning = Pruning {
        bitonic: limits.bitonic,
        root_first: branching.fixes_first_contact(),
    };
    for sequence in roots {
        let solution = solve_sequence(&tree.constraints, &sequence, double_area)?;
        nodes += 1;
        let id = tree.add_open();
        root_children.push(id);
        open.push(Node {
            id,
            bound: solution.certified_bound,
            sequence,
            waypoints: solution.waypoints,
            multipliers: solution.multipliers,
        });
    }
    tree.nodes[0] = SearchNode::Branch {
        constraint: 0,
        children: root_children,
    };
    let report = |outcome, bound, nodes, constraints: &[RotationConstraint]| RotationReport {
        outcome,
        bound,
        nodes,
        rotations: constraints
            .iter()
            .map(|constraint| constraint.rotation)
            .collect(),
    };
    while let Some(node) = open.pop() {
        if node.bound >= limits.target {
            let bound = node.bound;
            tree.close(node);
            for remaining in open.drain() {
                tree.close(remaining);
            }
            let report = report(RotationOutcome::Proved, bound, nodes, &tree.constraints);
            return Ok((report, tree));
        }
        let path =
            Polyline::from_origin(&node.waypoints[1..]).expect("solver waypoints are finite");
        if nodes >= limits.node_budget {
            let report = report(
                RotationOutcome::Exhausted(path),
                node.bound,
                nodes,
                &tree.constraints,
            );
            return Ok((report, tree));
        }
        let used: Vec<f64> = node
            .sequence
            .iter()
            .map(|contact| tree.constraints[contact.constraint].rotation)
            .collect();
        let trapping = branching.trapping(&path, forest, &used, limits.candidates.max(1));
        if trapping.is_empty() {
            let report = report(
                RotationOutcome::Escapes(path),
                node.bound,
                nodes,
                &tree.constraints,
            );
            return Ok((report, tree));
        }
        let mut strongest: Option<(f64, usize, Vec<Node>)> = None;
        for rotation in trapping {
            tree.constraints.push(constraint_at(rotation));
            let added = tree.constraints.len() - 1;
            let children = expand(&tree.constraints, &node, added, double_area, pruning)?;
            nodes += children.len();
            let weakest = children
                .iter()
                .map(|child| child.bound)
                .fold(f64::INFINITY, f64::min);
            if improves_on(weakest, strongest.as_ref().map(|(best, _, _)| *best)) {
                strongest = Some((weakest, added, children));
            }
        }
        let Some((_, constraint, children)) = strongest else {
            continue;
        };
        let mut child_ids = Vec::with_capacity(children.len());
        for mut child in children {
            child.id = tree.add_open();
            child_ids.push(child.id);
            if child.bound >= limits.target {
                closed_minimum = closed_minimum.min(child.bound);
                tree.close(child);
            } else {
                open.push(child);
            }
        }
        tree.nodes[node.id] = SearchNode::Branch {
            constraint,
            children: child_ids,
        };
    }
    let report = report(
        RotationOutcome::Proved,
        closed_minimum,
        nodes,
        &tree.constraints,
    );
    Ok((report, tree))
}

/// Children of `node` with constraint `added` merged in every way.
/// Contact orders a child may keep.
#[derive(Debug, Clone, Copy)]
struct Pruning {
    /// Only orders a standard path can have ([`is_deque_order`]).
    bitonic: bool,
    /// Only orders starting with a contact on the root constraint.
    root_first: bool,
}

impl Pruning {
    fn keeps(self, constraints: &[RotationConstraint], sequence: &[Contact]) -> bool {
        let root_first = !self.root_first
            || sequence
                .first()
                .is_none_or(|contact| contact.constraint == 0);
        root_first && (!self.bitonic || is_deque_order(constraints, sequence))
    }
}

fn expand(
    constraints: &[RotationConstraint],
    node: &Node,
    added: usize,
    double_area: f64,
    pruning: Pruning,
) -> Result<Vec<Node>, OrderedError> {
    insertions(&node.sequence, added)
        .into_par_iter()
        .filter(|sequence| pruning.keeps(constraints, sequence))
        .map(|sequence| {
            let solution = solve_sequence(constraints, &sequence, double_area)?;
            // A child only adds constraints: the parent multipliers still hold.
            let (bound, multipliers) = if solution.certified_bound >= node.bound {
                (solution.certified_bound, solution.multipliers)
            } else {
                (node.bound, node.multipliers.clone())
            };
            Ok(Node {
                id: 0,
                bound,
                sequence,
                waypoints: solution.waypoints,
                multipliers,
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const TOLERANCE: f64 = 1e-6;

    fn forest() -> Triangle {
        Triangle::gibbs_80_80_20()
    }

    #[test]
    fn one_rotation_costs_the_altitude_onto_the_longest_side() {
        let forest = forest();
        let constraints = [RotationConstraint::new(&forest, 0.3)];
        let longest_side = forest.side_lengths().into_iter().fold(0.0, f64::max);

        let best = insertions(&[], 0)
            .iter()
            .map(|sequence| {
                solve_sequence(&constraints, sequence, double_area(&forest))
                    .expect("solvable")
                    .certified_bound
            })
            .fold(f64::INFINITY, f64::min);

        assert!((best - double_area(&forest) / longest_side).abs() < TOLERANCE);
    }

    #[test]
    fn certified_bound_matches_primal_length() {
        let forest = forest();
        let constraints = [
            RotationConstraint::new(&forest, 0.0),
            RotationConstraint::new(&forest, 1.0),
        ];
        let sequence = &insertions(&insertions(&[], 0)[2], 1)[17];

        let solution =
            solve_sequence(&constraints, sequence, double_area(&forest)).expect("solvable");

        assert!((solution.certified_bound - solution.length).abs() < TOLERANCE);
    }

    #[test]
    fn certified_bound_does_not_depend_on_the_multiplier_scale() {
        let forest = forest();
        let constraints = [
            RotationConstraint::new(&forest, 0.0),
            RotationConstraint::new(&forest, 1.0),
        ];
        let sequence = &insertions(&insertions(&[], 0)[2], 1)[17];
        let used = used_constraints(sequence);
        let multipliers = [0.4, 0.7];
        let tripled = multipliers.map(|multiplier| 3.0 * multiplier);

        let original = certify(&constraints, sequence, &used, &multipliers, 1.0);
        let scaled = certify(&constraints, sequence, &used, &tripled, 1.0);

        assert!(
            (original - scaled).abs() < TOLERANCE,
            "{original} vs {scaled}"
        );
    }

    #[test]
    fn solved_path_meets_every_contact_constraint() {
        let forest = forest();
        let area = double_area(&forest);
        let constraints = [
            RotationConstraint::new(&forest, 0.0),
            RotationConstraint::new(&forest, 1.0),
        ];
        let sequence = &insertions(&insertions(&[], 0)[2], 1)[17];

        let solution = solve_sequence(&constraints, sequence, area).expect("solvable");

        let reached = |constraint: usize| -> f64 {
            sequence
                .iter()
                .zip(&solution.waypoints)
                .filter(|(contact, _)| contact.constraint == constraint)
                .map(|(contact, point)| constraints[constraint].contacts[contact.edge].dot(*point))
                .sum()
        };
        assert!((0..constraints.len()).all(|constraint| reached(constraint) >= area - TOLERANCE));
    }

    #[test]
    fn root_keeps_the_orders_with_edge_zero_before_edge_two() {
        let edge_orders: Vec<Vec<usize>> = root_sequences(0)
            .iter()
            .map(|sequence| sequence.iter().map(|contact| contact.edge).collect())
            .collect();

        assert_eq!(edge_orders.len(), 3);
        assert!(edge_orders.iter().all(|edges| {
            let position = |edge| edges.iter().position(|&other| other == edge);
            position(0) < position(2)
        }));
    }

    #[test]
    fn strictly_stronger_branching_replaces_the_best() {
        assert!(improves_on(0.6, Some(0.5)));
    }

    #[test]
    fn tied_branching_keeps_the_best() {
        assert!(!improves_on(0.5, Some(0.5)));
    }

    #[test]
    fn weaker_branching_keeps_the_best() {
        assert!(!improves_on(0.4, Some(0.5)));
    }

    #[test]
    fn root_children_count_against_the_node_budget() {
        let report = search_rotations(
            &forest(),
            RotationLimits {
                target: 2.0,
                node_budget: 3,
                candidates: 1,
                bitonic: false,
            },
        )
        .expect("solvable");

        assert_eq!(report.nodes, 3);
    }

    #[test]
    fn merges_three_contacts_in_every_way() {
        let base = insertions(&[], 0)[0].clone();

        let merged = insertions(&base, 1);

        assert_eq!(merged.len(), 4 * 5 * 6);
    }

    fn constraint_with_directions(degrees: [f64; 3]) -> RotationConstraint {
        RotationConstraint {
            rotation: 0.0,
            contacts: degrees
                .map(|angle: f64| Point::new(angle.to_radians().cos(), angle.to_radians().sin())),
        }
    }

    fn contacts(pairs: &[(usize, usize)]) -> Vec<Contact> {
        pairs
            .iter()
            .map(|&(constraint, edge)| Contact { constraint, edge })
            .collect()
    }

    #[test]
    fn accepts_a_cyclically_bitonic_contact_order() {
        let constraints = [
            constraint_with_directions([0.0, 120.0, 240.0]),
            constraint_with_directions([60.0, 180.0, 300.0]),
        ];
        let sequence = contacts(&[(0, 0), (1, 0), (1, 2), (0, 1), (0, 2), (1, 1)]);

        assert!(is_deque_order(&constraints, &sequence));
    }

    #[test]
    fn rejects_a_suffix_that_is_not_an_arc_of_directions() {
        let constraints = [
            constraint_with_directions([0.0, 120.0, 240.0]),
            constraint_with_directions([60.0, 180.0, 300.0]),
        ];
        let sequence = contacts(&[(0, 0), (1, 1), (1, 0), (0, 1), (0, 2), (1, 2)]);

        assert!(!is_deque_order(&constraints, &sequence));
    }

    #[test]
    fn equal_directions_may_be_visited_in_either_order() {
        let constraints = [
            constraint_with_directions([0.0, 120.0, 240.0]),
            constraint_with_directions([120.0, 240.0, 0.0]),
        ];
        let sequence = contacts(&[(0, 0), (1, 1), (0, 1), (1, 0), (0, 2), (1, 2)]);

        assert!(is_deque_order(&constraints, &sequence));
    }

    #[test]
    fn single_atom_search_stops_at_the_altitude_onto_the_longest_side() {
        let forest = forest();
        let longest_side = forest.side_lengths().into_iter().fold(0.0, f64::max);

        let report = search_atoms(
            &forest,
            &[0.3],
            RotationLimits {
                target: 2.0,
                node_budget: 1_000,
                candidates: 1,
                bitonic: false,
            },
        )
        .expect("solvable");

        assert!((report.bound - double_area(&forest) / longest_side).abs() < TOLERANCE);
    }

    #[test]
    fn atom_search_only_adds_atoms() {
        let atoms = [0.0, 1.0, 2.0];

        let report = search_atoms(
            &forest(),
            &atoms,
            RotationLimits {
                target: 2.0,
                node_budget: 1_000,
                candidates: 1,
                bitonic: false,
            },
        )
        .expect("solvable");

        assert!(
            report
                .rotations
                .iter()
                .all(|rotation| atoms.contains(rotation))
        );
    }

    #[test]
    fn margin_at_the_escape_tolerance_is_not_trapped() {
        assert!(!is_trapped(-ESCAPE_TOLERANCE));
    }

    #[test]
    fn margin_beyond_the_escape_tolerance_is_trapped() {
        assert!(is_trapped(-2.0 * ESCAPE_TOLERANCE));
    }

    fn gibbs_atoms() -> Vec<f64> {
        [
            0.0_f64, 20.0, 100.0, 120.0, 140.0, 220.0, 240.0, 260.0, 340.0,
        ]
        .iter()
        .map(|degrees| degrees.to_radians())
        .collect()
    }

    #[test]
    fn tight_path_is_not_trapped_anywhere() {
        let gibbs = Polyline::gibbs_conjecture();

        let trapping = Branching::Trapping.trapping(&gibbs, &forest(), &[], 3);

        assert!(trapping.is_empty(), "{trapping:?}");
    }

    #[test]
    fn tight_path_is_not_trapped_at_its_atoms() {
        let gibbs = Polyline::gibbs_conjecture();
        let atoms = gibbs_atoms();

        let trapping = Branching::Atoms(&atoms).trapping(&gibbs, &forest(), &[], 9);

        assert!(trapping.is_empty(), "{trapping:?}");
    }

    #[test]
    fn short_segment_is_trapped_at_every_unused_atom() {
        let segment = Polyline::from_origin(&[Point::new(0.5, 0.0)]).expect("valid");
        let atoms = [0.0, 1.0, 2.0];

        let mut trapping = Branching::Atoms(&atoms).trapping(&segment, &forest(), &[1.0], 3);
        trapping.sort_by(f64::total_cmp);

        assert_eq!(trapping, vec![0.0, 2.0]);
    }

    #[test]
    fn search_proves_one() {
        let report = search_rotations(
            &forest(),
            RotationLimits {
                target: 1.0,
                node_budget: 100_000,
                candidates: 3,
                bitonic: false,
            },
        )
        .expect("solvable");

        assert_eq!(report.outcome, RotationOutcome::Proved);
    }

    #[test]
    fn bound_never_exceeds_gibbs_path() {
        let report = search_rotations(
            &forest(),
            RotationLimits {
                target: 2.5,
                node_budget: 2_000,
                candidates: 3,
                bitonic: false,
            },
        )
        .expect("solvable");

        assert!(report.bound <= 2.0 + TOLERANCE);
    }

    fn cutting_limits() -> RotationLimits {
        RotationLimits {
            target: 2.0,
            node_budget: 1_000,
            candidates: 1,
            bitonic: true,
        }
    }

    #[test]
    fn each_cutting_round_adds_the_worst_rotation_of_the_previous_relaxed_path() {
        let rounds = cut_atoms(&forest(), &[0.3], cutting_limits(), 2).expect("solvable");

        let first = &rounds[0];
        let worst = first
            .worst
            .expect("a short relaxed path is trapped somewhere");
        assert_eq!(
            rounds[1].atoms,
            [first.atoms.as_slice(), &[worst.rotation]].concat()
        );
    }

    #[test]
    fn cutting_bounds_never_decrease() {
        let rounds = cut_atoms(&forest(), &[0.3], cutting_limits(), 4).expect("solvable");

        assert!(
            rounds
                .windows(2)
                .all(|pair| pair[0].report.bound <= pair[1].report.bound + TOLERANCE)
        );
    }

    fn grid_limits() -> RotationLimits {
        RotationLimits {
            target: 2.0,
            node_budget: 200_000,
            candidates: 1,
            bitonic: true,
        }
    }

    #[test]
    fn grid_search_reaches_the_plain_atom_bound() {
        let grid = AtomGrid::new(6).expect("non-empty grid");

        let symmetric = search_grid(&forest(), &grid, grid_limits()).expect("solvable");
        let plain = search_atoms(&forest(), &grid.atoms(), grid_limits()).expect("solvable");

        assert!((symmetric.bound - plain.bound).abs() < TOLERANCE);
    }

    #[test]
    fn grid_search_explores_fewer_nodes_than_plain_atom_search() {
        let grid = AtomGrid::new(6).expect("non-empty grid");

        let symmetric = search_grid(&forest(), &grid, grid_limits()).expect("solvable");
        let plain = search_atoms(&forest(), &grid.atoms(), grid_limits()).expect("solvable");

        assert!(symmetric.nodes < plain.nodes);
    }

    #[test]
    fn empty_grid_is_rejected() {
        assert!(AtomGrid::new(0).is_none());
    }

    #[test]
    fn grid_search_meets_the_right_leg_of_the_root_before_its_left_leg() {
        let atoms = AtomGrid::new(6).expect("non-empty grid").atoms();
        let limits = RotationLimits {
            node_budget: 0,
            ..grid_limits()
        };

        let (_, tree) = run_search(
            &forest(),
            &|rotation| RotationConstraint::new(&forest(), rotation),
            limits,
            Branching::Grid(&atoms),
        )
        .expect("solvable");

        let SearchNode::Branch { children, .. } = &tree.nodes[0] else {
            panic!("the root branches");
        };
        assert_eq!(children.len(), 3);
    }
}
