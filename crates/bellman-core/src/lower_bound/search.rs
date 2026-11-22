//! Branch and bound over visiting orders and exit edges.
//!
//! A node fixes an ordered list of `(placement, exit edge)` visits. Its ordered
//! sub-problem bounds every descendant from below, because descendants only
//! insert further visits. When the node's optimal path still fails some
//! placement, the most deeply trapped one is inserted at every position with
//! every exit edge: any path escaping all placements induces one of those
//! children, so the branching is complete.
//!
//! The reported bound is the minimum certified bound over terminal nodes
//! (leaves, pruned nodes, nodes left open by the budget), hence valid for the
//! whole finite placement set and so for the continuous problem.

use std::cmp::Ordering;
use std::collections::{BinaryHeap, HashSet};

use rayon::prelude::*;

use crate::escape::{BOUNDARY_TOLERANCE, Placement, escape_margin};
use crate::geometry::{HalfPlane, Point, Triangle};
use crate::lower_bound::ordered::{OrderedError, OrderedSolution, solve_ordered};
use crate::tight::tighten;

/// Stopping rules of the search.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SearchLimits {
    /// Length of a known escape path; nodes bounded above it are pruned.
    pub upper_bound: f64,
    /// Maximum number of explored nodes before the search stops.
    pub node_budget: usize,
    /// Refine each trapping grid placement into a deeper one (continuous oracle).
    pub deepen: bool,
}

/// Outcome of a search.
#[derive(Debug, Clone, PartialEq)]
pub struct SearchReport {
    /// Certified lower bound of the escape length over the placement set.
    pub certified_bound: f64,
    /// Shortest path found escaping every placement, `INFINITY` when none.
    pub best_length: f64,
    pub best_waypoints: Vec<Point>,
    pub explored_nodes: usize,
    /// False when the budget stopped the search before it closed every node.
    pub is_exhaustive: bool,
    /// Placements known at the end, grid plus those found by deepening.
    pub placement_count: usize,
}

/// Lower-bounds the escape length of `forest` over `placements`.
///
/// # Errors
/// Fails when a sub-problem cannot be solved.
pub fn search_lower_bound(
    forest: &Triangle,
    placements: &[Placement],
    limits: SearchLimits,
) -> Result<SearchReport, OrderedError> {
    let mut searcher = Searcher {
        forest,
        placements: placements.to_vec(),
        exits: placements
            .iter()
            .map(|placement| placement.exit_half_planes(forest))
            .collect(),
        limits,
        incumbent: limits.upper_bound,
        best_length: f64::INFINITY,
        best_waypoints: Vec::new(),
        terminal_minimum: f64::INFINITY,
        explored_nodes: 0,
        is_exhaustive: true,
        seen_sequences: HashSet::new(),
    };
    searcher.run(Node {
        visits: Vec::new(),
        solution: solve_ordered(&[])?,
    })?;
    Ok(SearchReport {
        certified_bound: searcher.terminal_minimum,
        best_length: searcher.best_length,
        best_waypoints: searcher.best_waypoints,
        explored_nodes: searcher.explored_nodes,
        is_exhaustive: searcher.is_exhaustive,
        placement_count: searcher.placements.len(),
    })
}

/// One visit of the ordered sequence: escape `placement` through `edge`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct Visit {
    placement: usize,
    edge: usize,
}

struct Node {
    visits: Vec<Visit>,
    solution: OrderedSolution,
}

/// Min-heap order on the certified bound.
struct ByBound(Node);

impl PartialEq for ByBound {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == Ordering::Equal
    }
}

impl Eq for ByBound {}

impl PartialOrd for ByBound {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for ByBound {
    fn cmp(&self, other: &Self) -> Ordering {
        other
            .0
            .solution
            .certified_bound
            .total_cmp(&self.0.solution.certified_bound)
    }
}

struct Searcher<'problem> {
    forest: &'problem Triangle,
    placements: Vec<Placement>,
    exits: Vec<[HalfPlane; 3]>,
    limits: SearchLimits,
    incumbent: f64,
    best_length: f64,
    best_waypoints: Vec<Point>,
    terminal_minimum: f64,
    explored_nodes: usize,
    is_exhaustive: bool,
    /// Sequences already queued: different branches can rebuild the same one.
    seen_sequences: HashSet<Vec<Visit>>,
}

impl Searcher<'_> {
    /// Best-first: always expand the open node of smallest bound, so the
    /// smallest open bound is a valid global bound at any moment.
    fn run(&mut self, root: Node) -> Result<(), OrderedError> {
        let mut open = BinaryHeap::from([ByBound(root)]);
        while let Some(ByBound(node)) = open.pop() {
            let bound = node.solution.certified_bound;
            if bound >= self.incumbent {
                // Every remaining open node is bounded at least as high.
                self.close(bound);
                return Ok(());
            }
            if self.explored_nodes >= self.limits.node_budget {
                self.is_exhaustive = false;
                self.close(bound);
                return Ok(());
            }
            self.explored_nodes += 1;
            match self.most_trapped(&node.solution.waypoints) {
                None => self.record_leaf(node),
                Some(trapped) => open.extend(
                    self.children(&node.visits, trapped)?
                        .into_iter()
                        .map(ByBound),
                ),
            }
        }
        Ok(())
    }

    fn record_leaf(&mut self, node: Node) {
        self.close(node.solution.certified_bound);
        if node.solution.length < self.best_length {
            self.best_length = node.solution.length;
            self.best_waypoints = node.solution.waypoints;
            self.incumbent = self.incumbent.min(self.best_length);
        }
    }

    fn close(&mut self, bound: f64) {
        self.terminal_minimum = self.terminal_minimum.min(bound);
    }

    /// Placement whose best path vertex stays deepest inside the forest; with
    /// `deepen`, refined off the grid and registered as a new placement.
    fn most_trapped(&mut self, waypoints: &[Point]) -> Option<usize> {
        let vertices: Vec<Point> = std::iter::once(Point::ORIGIN)
            .chain(waypoints.iter().copied())
            .collect();
        let (index, margin) = self
            .placements
            .iter()
            .enumerate()
            .map(|(index, placement)| {
                (
                    index,
                    escape_margin(vertices.iter().copied(), self.forest, *placement),
                )
            })
            .filter(|(_, margin)| *margin < -BOUNDARY_TOLERANCE)
            .min_by(|left, right| left.1.total_cmp(&right.1))?;
        if !self.limits.deepen {
            return Some(index);
        }
        let deeper = tighten(&vertices, self.forest, self.placements[index]);
        if deeper.margin >= margin {
            return Some(index);
        }
        self.placements.push(deeper.placement);
        self.exits
            .push(deeper.placement.exit_half_planes(self.forest));
        Some(self.placements.len() - 1)
    }

    fn children(&mut self, visits: &[Visit], trapped: usize) -> Result<Vec<Node>, OrderedError> {
        let mut new_sequences = Vec::with_capacity(3 * (visits.len() + 1));
        for position in 0..=visits.len() {
            for edge in 0..3 {
                let mut child_visits = visits.to_vec();
                child_visits.insert(
                    position,
                    Visit {
                        placement: trapped,
                        edge,
                    },
                );
                if self.seen_sequences.insert(child_visits.clone()) {
                    new_sequences.push(child_visits);
                }
            }
        }
        let exits = &self.exits;
        new_sequences
            .into_par_iter()
            .map(|child_visits| {
                let half_planes: Vec<HalfPlane> = child_visits
                    .iter()
                    .map(|visit| exits[visit.placement][visit.edge])
                    .collect();
                Ok(Node {
                    solution: solve_ordered(&half_planes)?,
                    visits: child_visits,
                })
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::escape::placement_grid;

    const GENEROUS: SearchLimits = SearchLimits {
        upper_bound: f64::INFINITY,
        node_budget: 1_000_000,
        deepen: false,
    };

    #[test]
    fn no_placement_needs_no_walking() {
        let forest = Triangle::gibbs_80_80_20();

        let report = search_lower_bound(&forest, &[], GENEROUS).expect("solvable");

        assert_eq!(report.certified_bound, 0.0);
        assert!(report.is_exhaustive);
    }

    #[test]
    fn single_incenter_placement_costs_inradius() {
        let forest = Triangle::gibbs_80_80_20();
        let placement = Placement {
            start: forest.incenter(),
            rotation: 0.3,
        };

        let report = search_lower_bound(&forest, &[placement], GENEROUS).expect("solvable");

        assert!((report.certified_bound - forest.inradius()).abs() < 1e-6);
    }

    #[test]
    fn grid_bound_stays_below_gibbs_conjecture() {
        let forest = Triangle::gibbs_80_80_20();
        let placements = placement_grid(&forest, 3, 6);

        let report = search_lower_bound(&forest, &placements, GENEROUS).expect("solvable");

        assert!(report.is_exhaustive);
        assert!(report.certified_bound <= report.best_length + 1e-9);
        assert!(report.best_length <= 2.0 + 1e-6);
    }

    #[test]
    fn refining_the_grid_never_lowers_the_bound() {
        let forest = Triangle::gibbs_80_80_20();
        let coarse = placement_grid(&forest, 3, 4);
        let fine = placement_grid(&forest, 3, 8);

        let coarse_bound = search_lower_bound(&forest, &coarse, GENEROUS).expect("solvable");
        let fine_bound = search_lower_bound(&forest, &fine, GENEROUS).expect("solvable");

        assert!(fine_bound.certified_bound >= coarse_bound.certified_bound - 1e-6);
    }

    #[test]
    fn exhausted_budget_still_returns_a_weaker_valid_bound() {
        let forest = Triangle::gibbs_80_80_20();
        let placements = placement_grid(&forest, 3, 8);
        let tight = SearchLimits {
            node_budget: 2,
            ..GENEROUS
        };

        let partial = search_lower_bound(&forest, &placements, tight).expect("solvable");
        let full = search_lower_bound(&forest, &placements, GENEROUS).expect("solvable");

        assert!(!partial.is_exhaustive);
        assert!(partial.certified_bound <= full.certified_bound + 1e-9);
    }

    #[test]
    fn deepening_registers_new_placements_and_stays_below_gibbs() {
        let forest = Triangle::gibbs_80_80_20();
        let placements = placement_grid(&forest, 3, 8);
        let deepening = SearchLimits {
            deepen: true,
            node_budget: 200,
            ..GENEROUS
        };

        let report = search_lower_bound(&forest, &placements, deepening).expect("solvable");

        assert!(report.placement_count > placements.len());
        assert!(report.certified_bound <= 2.0 + 1e-6);
    }

    #[test]
    fn pruning_by_upper_bound_keeps_the_bound_valid() {
        let forest = Triangle::gibbs_80_80_20();
        let placements = placement_grid(&forest, 3, 8);
        let pruned_limits = SearchLimits {
            upper_bound: 2.0,
            ..GENEROUS
        };

        let pruned = search_lower_bound(&forest, &placements, pruned_limits).expect("solvable");
        let full = search_lower_bound(&forest, &placements, GENEROUS).expect("solvable");

        assert!(pruned.certified_bound <= full.best_length + 1e-6);
        assert!((pruned.certified_bound - full.certified_bound).abs() < 1e-6);
    }
}
