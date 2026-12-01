//! Exact certificate of a lower bound from whole rotations.
//!
//! The search runs on a rational forest just inside the real one, with
//! Pythagorean rotations, so every contact vector `ℓ_i R₋θ n_i` and twice the
//! area are rational. A leaf with multipliers `μ` proves `L ≥ B` when
//! `B²‖S_k‖² ≤ (2A Σμ)²` for every suffix sum `S_k`: no square root, no rounding.
//! Each branch must list every insertion of a constraint absent from its
//! sequence, so the leaves cover every order in which a path meets contacts.

use num_bigint::BigInt;
use std::cmp::Ordering;

use num_traits::{Signed, Zero};
use rayon::prelude::*;
use thiserror::Error;

use super::exact::{ExactForest, ExactVector, Rational, pythagorean_direction, rational_nearest};
use super::ordered::OrderedError;
use super::rotations::{
    Branching, Contact, RotationConstraint, RotationLimits, RotationOutcome, SearchNode,
    insertions, root_sequences, run_search, suffixes_are_arcs,
};

/// Denominator of the rounded multipliers, after scaling the largest to one.
const MULTIPLIER_DENOMINATOR: i64 = 1 << 40;
/// Extra target of the floating-point search, absorbing multiplier rounding.
const TARGET_SAFETY: f64 = 1e-6;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CertificateNode {
    /// Children are the insertions of `constraint` into the node sequence.
    Branch {
        constraint: usize,
        children: Vec<usize>,
    },
    /// Multipliers by constraint index, strictly increasing.
    Leaf { multipliers: Vec<(usize, Rational)> },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RotationCertificate {
    /// Unit rational direction of every constraint.
    pub directions: Vec<ExactVector>,
    /// Search tree, root first; a child always comes after its parent.
    pub nodes: Vec<CertificateNode>,
    /// Branches keep only the insertions in deque order
    /// ([`is_exact_deque_order`]), valid for shortest standard paths.
    pub bitonic: bool,
}

impl RotationCertificate {
    #[must_use]
    pub fn leaf_count(&self) -> usize {
        self.nodes
            .iter()
            .filter(|node| matches!(node, CertificateNode::Leaf { .. }))
            .count()
    }
}

#[derive(Debug, Error)]
pub enum CertificateError {
    #[error(transparent)]
    Search(#[from] OrderedError),
    #[error("search stopped at bound {0} before reaching the target")]
    NotProved(f64),
    #[error("node {0} is malformed")]
    Malformed(usize),
    #[error("leaf {0} does not reach the target")]
    TooShort(usize),
}

fn rational(value: i64) -> Rational {
    Rational::from_integer(BigInt::from(value))
}

/// `ℓ_i n_i` for the base, right and left sides of `forest`.
fn edge_contacts(forest: &ExactForest) -> [ExactVector; 3] {
    let half = Rational::new(BigInt::from(1), BigInt::from(2));
    [
        ExactVector::new(Rational::zero(), rational(-1)),
        ExactVector::new(forest.height.clone(), half.clone()),
        ExactVector::new(-forest.height.clone(), half),
    ]
}

fn rotated_contacts(edges: &[ExactVector; 3], direction: &ExactVector) -> [ExactVector; 3] {
    edges.clone().map(|contact| contact.unrotated(direction))
}

/// Proves `limits.target` on `forest` by search, with exact data throughout.
///
/// # Errors
/// Fails when a conic sub-problem cannot be solved or the search does not
/// reach the target within its budget.
pub fn build(
    forest: &ExactForest,
    limits: RotationLimits,
) -> Result<RotationCertificate, CertificateError> {
    build_with(forest, limits, Branching::Trapping)
}

/// Proves `limits.target` on `forest` from the Pythagorean rotations nearest
/// to `atoms` only: any finite family of rotations bounds every escape path.
///
/// # Errors
/// Fails when a conic sub-problem cannot be solved or the atoms do not reach
/// the target within the budget.
pub fn build_from_atoms(
    forest: &ExactForest,
    atoms: &[f64],
    limits: RotationLimits,
) -> Result<RotationCertificate, CertificateError> {
    build_with(forest, limits, Branching::Atoms(atoms))
}

fn build_with(
    forest: &ExactForest,
    limits: RotationLimits,
    branching: Branching,
) -> Result<RotationCertificate, CertificateError> {
    let edges = edge_contacts(forest);
    let constraint_at = |rotation: f64| RotationConstraint {
        rotation,
        contacts: rotated_contacts(&edges, &pythagorean_direction(rotation))
            .map(|contact| contact.to_point()),
    };
    let search_limits = RotationLimits {
        target: limits.target + TARGET_SAFETY,
        ..limits
    };
    let (report, tree) = run_search(&forest.triangle(), &constraint_at, search_limits, branching)?;
    if report.outcome != RotationOutcome::Proved {
        return Err(CertificateError::NotProved(report.bound));
    }
    let (rotations, merged) = merge_equal_rotations(&tree.constraints);
    let nodes = tree
        .nodes
        .into_iter()
        .enumerate()
        .map(|(id, node)| match node {
            SearchNode::Branch {
                constraint,
                children,
            } => Ok(CertificateNode::Branch {
                constraint: merged[constraint],
                children,
            }),
            SearchNode::Leaf { multipliers } => Ok(CertificateNode::Leaf {
                multipliers: rational_multipliers(
                    multipliers
                        .into_iter()
                        .map(|(constraint, multiplier)| (merged[constraint], multiplier))
                        .collect(),
                ),
            }),
            SearchNode::Open => Err(CertificateError::Malformed(id)),
        })
        .collect::<Result<_, _>>()?;
    Ok(RotationCertificate {
        directions: rotations.into_iter().map(pythagorean_direction).collect(),
        nodes,
        bitonic: limits.bitonic,
    })
}

/// Distinct rotations in order of first use, and the index of each constraint
/// among them: atom searches add a fresh constraint at every insertion of an
/// atom, so the same rotation recurs across branches.
fn merge_equal_rotations(constraints: &[RotationConstraint]) -> (Vec<f64>, Vec<usize>) {
    let mut rotations: Vec<f64> = Vec::new();
    let merged = constraints
        .iter()
        .map(|constraint| {
            rotations
                .iter()
                .position(|rotation| rotation.to_bits() == constraint.rotation.to_bits())
                .unwrap_or_else(|| {
                    rotations.push(constraint.rotation);
                    rotations.len() - 1
                })
        })
        .collect();
    (rotations, merged)
}

/// Multipliers scaled so the largest is one, rounded, zeros dropped.
fn rational_multipliers(mut multipliers: Vec<(usize, f64)>) -> Vec<(usize, Rational)> {
    multipliers.sort_by_key(|&(constraint, _)| constraint);
    let largest = multipliers
        .iter()
        .map(|&(_, multiplier)| multiplier)
        .fold(0.0, f64::max);
    if largest <= 0.0 {
        return Vec::new();
    }
    multipliers
        .into_iter()
        .map(|(constraint, multiplier)| {
            (
                constraint,
                rational_nearest(multiplier / largest, MULTIPLIER_DENOMINATOR),
            )
        })
        .filter(|(_, multiplier)| multiplier.is_positive())
        .collect()
}

/// Checks in rational arithmetic that every path escaping `forest` is at
/// least `target` long.
///
/// # Errors
/// Names the first malformed node or the first leaf below the target.
pub fn verify(
    certificate: &RotationCertificate,
    forest: &ExactForest,
    target: &Rational,
) -> Result<(), CertificateError> {
    let contacts = certificate_contacts(certificate, forest);
    let leaf_check = LeafCheck {
        contacts: &contacts,
        double_area: forest.height.clone(),
        target_squared: target * target,
    };
    leaves(certificate, &angular_ranks(&contacts))?
        .par_iter()
        .try_for_each(|leaf| leaf_check.check(leaf))
}

fn certificate_contacts(
    certificate: &RotationCertificate,
    forest: &ExactForest,
) -> Vec<[ExactVector; 3]> {
    let edges = edge_contacts(forest);
    certificate
        .directions
        .iter()
        .map(|direction| rotated_contacts(&edges, direction))
        .collect()
}

/// Contact sequence met on the way to every node, root first, so a generator
/// does not have to enumerate and filter every insertion again.
///
/// # Errors
/// Names the first malformed node.
pub fn node_sequences(
    certificate: &RotationCertificate,
    forest: &ExactForest,
) -> Result<Vec<Vec<Contact>>, CertificateError> {
    let ranks = angular_ranks(&certificate_contacts(certificate, forest));
    let mut sequences = vec![Vec::new(); certificate.nodes.len()];
    walk(certificate, &ranks, |id, sequence| {
        sequences[id] = sequence.to_vec()
    })?;
    Ok(sequences)
}

struct Leaf<'a> {
    id: usize,
    sequence: Vec<Contact>,
    multipliers: &'a [(usize, Rational)],
}

/// Every leaf with the contact sequence leading to it.
fn leaves<'a>(
    certificate: &'a RotationCertificate,
    ranks: &[[usize; 3]],
) -> Result<Vec<Leaf<'a>>, CertificateError> {
    let mut found = Vec::new();
    walk(certificate, ranks, |id, sequence| {
        if let CertificateNode::Leaf { multipliers } = &certificate.nodes[id] {
            found.push(Leaf {
                id,
                sequence: sequence.to_vec(),
                multipliers,
            });
        }
    })?;
    Ok(found)
}

/// Visits every node with its contact sequence, after checking that each
/// branch lists every insertion of a fresh constraint.
fn walk(
    certificate: &RotationCertificate,
    ranks: &[[usize; 3]],
    mut visit: impl FnMut(usize, &[Contact]),
) -> Result<(), CertificateError> {
    let mut pending = vec![(0, Vec::new())];
    while let Some((id, sequence)) = pending.pop() {
        let node = certificate
            .nodes
            .get(id)
            .ok_or(CertificateError::Malformed(id))?;
        visit(id, &sequence);
        match node {
            CertificateNode::Leaf { .. } => {}
            CertificateNode::Branch {
                constraint,
                children,
            } => {
                let is_fresh = *constraint < certificate.directions.len()
                    && sequence
                        .iter()
                        .all(|contact| contact.constraint != *constraint);
                let mut merged = if id == 0 {
                    root_sequences(*constraint)
                } else {
                    insertions(&sequence, *constraint)
                };
                if certificate.bitonic && is_fresh {
                    merged.retain(|candidate| is_exact_deque_order(ranks, candidate));
                }
                if !is_fresh
                    || merged.len() != children.len()
                    || children.iter().any(|&child| child <= id)
                {
                    return Err(CertificateError::Malformed(id));
                }
                pending.extend(children.iter().copied().zip(merged));
            }
        }
    }
    Ok(())
}

/// Rank of every contact direction in exact angular order, equal directions
/// sharing a rank: ranked once, so each branch compares integers only.
fn angular_ranks(contacts: &[[ExactVector; 3]]) -> Vec<[usize; 3]> {
    let mut order: Vec<(usize, usize)> = (0..contacts.len())
        .flat_map(|constraint| (0..3).map(move |edge| (constraint, edge)))
        .collect();
    let direction = |&(constraint, edge): &(usize, usize)| &contacts[constraint][edge];
    order.sort_by(|left, right| angular_order(direction(left), direction(right)));
    let mut ranks = vec![[0; 3]; contacts.len()];
    let mut rank = 0;
    for (position, entry) in order.iter().enumerate() {
        if position > 0
            && angular_order(direction(&order[position - 1]), direction(entry)) != Ordering::Equal
        {
            rank += 1;
        }
        ranks[entry.0][entry.1] = rank;
    }
    ranks
}

/// [`is_deque_order`](super::rotations) with directions ranked exactly.
fn is_exact_deque_order(ranks: &[[usize; 3]], sequence: &[Contact]) -> bool {
    let global: Vec<usize> = sequence
        .iter()
        .map(|contact| ranks[contact.constraint][contact.edge])
        .collect();
    let mut distinct = global.clone();
    distinct.sort_unstable();
    distinct.dedup();
    let local: Vec<usize> = global
        .iter()
        .map(|rank| distinct.partition_point(|other| other < rank))
        .collect();
    suffixes_are_arcs(&local, distinct.len())
}

/// Order of polar angles in `[0, 2π)`, exact.
fn angular_order(left: &ExactVector, right: &ExactVector) -> Ordering {
    let lower_half = |vector: &ExactVector| {
        !(vector.y.is_positive() || (vector.y.is_zero() && vector.x.is_positive()))
    };
    let cross = &left.x * &right.y - &left.y * &right.x;
    lower_half(left)
        .cmp(&lower_half(right))
        .then_with(|| Rational::zero().cmp(&cross))
}

struct LeafCheck<'a> {
    contacts: &'a [[ExactVector; 3]],
    double_area: Rational,
    target_squared: Rational,
}

impl LeafCheck<'_> {
    /// Summation by parts with the first contact pinned:
    /// `2A Σμ ≤ Σ_k S_k·(q_k − q_{k−1}) ≤ max‖S_k‖ · L`.
    fn check(&self, leaf: &Leaf<'_>) -> Result<(), CertificateError> {
        let is_well_formed = leaf
            .multipliers
            .windows(2)
            .all(|pair| pair[0].0 < pair[1].0)
            && leaf.multipliers.iter().all(|(constraint, multiplier)| {
                !multiplier.is_negative()
                    && leaf
                        .sequence
                        .iter()
                        .any(|contact| contact.constraint == *constraint)
            });
        if !is_well_formed {
            return Err(CertificateError::Malformed(leaf.id));
        }
        let weight = |constraint: usize| {
            leaf.multipliers
                .binary_search_by_key(&constraint, |(index, _)| *index)
                .map_or_else(|_| Rational::zero(), |row| leaf.multipliers[row].1.clone())
        };
        let total: Rational = leaf
            .multipliers
            .iter()
            .map(|(_, multiplier)| multiplier)
            .sum();
        let proved = &self.double_area * total;
        let proved_squared = &proved * &proved;
        let mut suffix_sum = ExactVector::zero();
        for contact in leaf.sequence.iter().skip(1).rev() {
            let vector = &self.contacts[contact.constraint][contact.edge];
            suffix_sum = suffix_sum.plus(&vector.scaled(&weight(contact.constraint)));
            if &self.target_squared * suffix_sum.norm_squared() > proved_squared {
                return Err(CertificateError::TooShort(leaf.id));
            }
        }
        if proved.is_positive() {
            Ok(())
        } else {
            Err(CertificateError::TooShort(leaf.id))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn certificate_of_one() -> RotationCertificate {
        build(
            &ExactForest::below_gibbs(),
            RotationLimits {
                target: 1.0,
                node_budget: 100_000,
                candidates: 3,
                bitonic: false,
            },
        )
        .expect("one is provable")
    }

    fn atom_certificate(atoms: &[f64], target: f64) -> RotationCertificate {
        build_from_atoms(
            &ExactForest::below_gibbs(),
            atoms,
            RotationLimits {
                target,
                node_budget: 100_000,
                candidates: 1,
                bitonic: true,
            },
        )
        .expect("target is provable from the atoms")
    }

    fn ninety_degree_atoms() -> Vec<f64> {
        (0..4)
            .map(|index| std::f64::consts::FRAC_PI_2 * f64::from(index))
            .collect()
    }

    #[test]
    fn atom_certificate_verifies() {
        let certificate = atom_certificate(&ninety_degree_atoms(), 1.0);

        let verdict = verify(&certificate, &ExactForest::below_gibbs(), &rational(1));

        assert!(verdict.is_ok(), "{verdict:?}");
    }

    #[test]
    fn atom_certificate_uses_only_the_given_atoms() {
        let atoms = ninety_degree_atoms();

        let certificate = atom_certificate(&atoms, 1.0);

        let allowed: Vec<ExactVector> = atoms
            .iter()
            .map(|atom| pythagorean_direction(*atom))
            .collect();
        assert!(
            certificate
                .directions
                .iter()
                .all(|direction| allowed.contains(direction))
        );
    }

    #[test]
    fn atom_certificate_lists_each_atom_once() {
        let atoms: Vec<f64> = (0..9)
            .map(|index| std::f64::consts::TAU * f64::from(index) / 9.0)
            .collect();

        let certificate = atom_certificate(&atoms, 1.5);

        assert!(certificate.directions.len() <= atoms.len());
    }

    #[test]
    fn edge_contacts_cancel() {
        let edges = edge_contacts(&ExactForest::below_gibbs());

        let total = edges[0].plus(&edges[1]).plus(&edges[2]);

        assert_eq!(total, ExactVector::zero());
    }

    #[test]
    fn node_sequences_extend_the_parent_by_the_branch_constraint() {
        let forest = ExactForest::below_gibbs();
        let certificate = certificate_of_one();

        let sequences = node_sequences(&certificate, &forest).expect("certificate is well formed");

        assert_eq!(sequences.len(), certificate.nodes.len());
        assert!(sequences[0].is_empty());
        for (sequence, node) in sequences.iter().zip(&certificate.nodes) {
            if let CertificateNode::Branch {
                constraint,
                children,
            } = node
            {
                for &child in children {
                    let added: Vec<&Contact> = sequences[child]
                        .iter()
                        .filter(|contact| contact.constraint == *constraint)
                        .collect();
                    assert_eq!(added.len(), 3);
                    assert_eq!(sequences[child].len(), sequence.len() + 3);
                }
            }
        }
    }

    #[test]
    fn certificate_of_one_verifies() {
        let certificate = certificate_of_one();

        let verdict = verify(&certificate, &ExactForest::below_gibbs(), &rational(1));

        assert!(verdict.is_ok(), "{verdict:?}");
    }

    #[test]
    fn certificate_of_one_does_not_prove_two() {
        let certificate = certificate_of_one();

        let verdict = verify(&certificate, &ExactForest::below_gibbs(), &rational(2));

        assert!(matches!(verdict, Err(CertificateError::TooShort(_))));
    }

    fn pruned_certificate_of_three_halves() -> RotationCertificate {
        build(
            &ExactForest::below_gibbs(),
            RotationLimits {
                target: 1.5,
                node_budget: 100_000,
                candidates: 1,
                bitonic: true,
            },
        )
        .expect("three halves is provable with pruning")
    }

    #[test]
    fn pruned_certificate_verifies() {
        let certificate = pruned_certificate_of_three_halves();

        let verdict = verify(
            &certificate,
            &ExactForest::below_gibbs(),
            &Rational::new(BigInt::from(3), BigInt::from(2)),
        );

        assert!(verdict.is_ok(), "{verdict:?}");
    }

    #[test]
    fn pruned_branches_are_rejected_without_the_pruning_rule() {
        let mut certificate = pruned_certificate_of_three_halves();
        certificate.bitonic = false;

        let verdict = verify(
            &certificate,
            &ExactForest::below_gibbs(),
            &Rational::new(BigInt::from(3), BigInt::from(2)),
        );

        assert!(matches!(verdict, Err(CertificateError::Malformed(_))));
    }

    fn unit(degrees: f64) -> ExactVector {
        pythagorean_direction(degrees.to_radians())
    }

    #[test]
    fn exact_order_rejects_a_suffix_that_is_not_an_arc() {
        let contacts = [
            [unit(0.0), unit(120.0), unit(240.0)],
            [unit(60.0), unit(180.0), unit(300.0)],
        ];
        let sequence: Vec<Contact> = [(0, 0), (1, 1), (1, 0), (0, 1), (0, 2), (1, 2)]
            .iter()
            .map(|&(constraint, edge)| Contact { constraint, edge })
            .collect();

        assert!(!is_exact_deque_order(&angular_ranks(&contacts), &sequence));
    }

    #[test]
    fn exact_order_accepts_a_cyclically_bitonic_order() {
        let contacts = [
            [unit(0.0), unit(120.0), unit(240.0)],
            [unit(60.0), unit(180.0), unit(300.0)],
        ];
        let sequence: Vec<Contact> = [(0, 0), (1, 0), (1, 2), (0, 1), (0, 2), (1, 1)]
            .iter()
            .map(|&(constraint, edge)| Contact { constraint, edge })
            .collect();

        assert!(is_exact_deque_order(&angular_ranks(&contacts), &sequence));
    }

    #[test]
    fn missing_child_is_rejected() {
        let mut certificate = certificate_of_one();
        if let CertificateNode::Branch { children, .. } = &mut certificate.nodes[0] {
            children.pop();
        }

        let verdict = verify(&certificate, &ExactForest::below_gibbs(), &rational(1));

        assert!(matches!(verdict, Err(CertificateError::Malformed(0))));
    }

    fn one_constraint_leaf(multipliers: &[(usize, Rational)]) -> Leaf<'_> {
        Leaf {
            id: 7,
            sequence: (0..3)
                .map(|edge| Contact {
                    constraint: 0,
                    edge,
                })
                .collect(),
            multipliers,
        }
    }

    /// Contacts met in edge order: the largest suffix sum is the left side
    /// contact, so the bound is `h / ℓ_left`, whose square is rational.
    fn one_constraint_check(
        target_squared: Rational,
    ) -> (Vec<[ExactVector; 3]>, Rational, Rational) {
        let forest = ExactForest::below_gibbs();
        let identity = ExactVector::new(rational(1), Rational::zero());
        let contacts = vec![rotated_contacts(&edge_contacts(&forest), &identity)];
        let left_squared = contacts[0][2].norm_squared();
        let exact_squared = &forest.height * &forest.height / left_squared;
        (contacts, forest.height, target_squared + exact_squared)
    }

    #[test]
    fn leaf_reaches_its_exact_bound() {
        let (contacts, double_area, target_squared) = one_constraint_check(Rational::zero());
        let check = LeafCheck {
            contacts: &contacts,
            double_area,
            target_squared,
        };
        let multipliers = [(0, rational(1))];

        let verdict = check.check(&one_constraint_leaf(&multipliers));

        assert!(verdict.is_ok(), "{verdict:?}");
    }

    #[test]
    fn leaf_does_not_reach_beyond_its_exact_bound() {
        let tiny = Rational::new(BigInt::from(1), BigInt::from(1_000_000_000_000_i64));
        let (contacts, double_area, target_squared) = one_constraint_check(tiny);
        let check = LeafCheck {
            contacts: &contacts,
            double_area,
            target_squared,
        };
        let multipliers = [(0, rational(1))];

        let verdict = check.check(&one_constraint_leaf(&multipliers));

        assert!(matches!(verdict, Err(CertificateError::TooShort(7))));
    }

    #[test]
    fn multiplier_on_a_constraint_off_the_path_is_rejected() {
        let (contacts, double_area, target_squared) = one_constraint_check(Rational::zero());
        let check = LeafCheck {
            contacts: &contacts,
            double_area,
            target_squared,
        };
        let multipliers = [(0, rational(1)), (1, rational(5))];

        let verdict = check.check(&one_constraint_leaf(&multipliers));

        assert!(matches!(verdict, Err(CertificateError::Malformed(7))));
    }

    fn first_inner_branch(certificate: &RotationCertificate) -> usize {
        certificate
            .nodes
            .iter()
            .enumerate()
            .skip(1)
            .find_map(|(id, node)| matches!(node, CertificateNode::Branch { .. }).then_some(id))
            .expect("the search branched below the root")
    }

    fn set_branch_constraint(certificate: &mut RotationCertificate, id: usize, value: usize) {
        if let CertificateNode::Branch { constraint, .. } = &mut certificate.nodes[id] {
            *constraint = value;
        }
    }

    #[test]
    fn constraint_already_on_the_path_is_rejected() {
        let mut certificate = certificate_of_one();
        let branch = first_inner_branch(&certificate);
        set_branch_constraint(&mut certificate, branch, 0);

        let verdict = verify(&certificate, &ExactForest::below_gibbs(), &rational(1));

        assert!(matches!(verdict, Err(CertificateError::Malformed(id)) if id == branch));
    }

    #[test]
    fn unknown_constraint_is_rejected() {
        let mut certificate = certificate_of_one();
        let branch = first_inner_branch(&certificate);
        let unknown = certificate.directions.len();
        set_branch_constraint(&mut certificate, branch, unknown);

        let verdict = verify(&certificate, &ExactForest::below_gibbs(), &rational(1));

        assert!(matches!(verdict, Err(CertificateError::Malformed(id)) if id == branch));
    }

    #[test]
    fn leaf_count_matches_the_reached_leaves() {
        let certificate = certificate_of_one();

        let reached = leaves(&certificate, &[]).expect("well formed").len();

        assert_eq!(certificate.leaf_count(), reached);
    }

    #[test]
    fn repeated_multiplier_is_rejected() {
        let mut certificate = certificate_of_one();
        let leaf = certificate
            .nodes
            .iter_mut()
            .find_map(|node| match node {
                CertificateNode::Leaf { multipliers } if !multipliers.is_empty() => {
                    Some(multipliers)
                }
                _ => None,
            })
            .expect("some leaf has multipliers");
        let first = leaf[0].clone();
        leaf.insert(0, first);

        let verdict = verify(&certificate, &ExactForest::below_gibbs(), &rational(1));

        assert!(matches!(verdict, Err(CertificateError::Malformed(_))));
    }

    #[test]
    fn largest_multiplier_becomes_one() {
        let scaled = rational_multipliers(vec![(1, 1.0), (0, 2.0)]);

        assert_eq!(
            scaled,
            vec![
                (0, rational(1)),
                (1, Rational::new(BigInt::from(1), BigInt::from(2)))
            ]
        );
    }

    #[test]
    fn angular_order_starts_at_the_positive_x_axis() {
        let east = ExactVector::new(rational(1), Rational::zero());
        let west = ExactVector::new(rational(-1), Rational::zero());

        assert_eq!(angular_order(&east, &west), Ordering::Less);
    }

    #[test]
    fn search_must_clear_the_target_by_the_safety_margin() {
        let limits = |target: f64| RotationLimits {
            target,
            node_budget: 1,
            candidates: 1,
            bitonic: false,
        };
        let Err(CertificateError::NotProved(root_bound)) =
            build(&ExactForest::below_gibbs(), limits(2.0))
        else {
            panic!("a single node cannot prove two");
        };

        let verdict = build(
            &ExactForest::below_gibbs(),
            limits(root_bound - TARGET_SAFETY / 2.0),
        );

        assert!(matches!(verdict, Err(CertificateError::NotProved(_))));
    }
}
