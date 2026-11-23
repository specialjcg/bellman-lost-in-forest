//! Exact rational geometry, so a proof assistant can re-check certificates.
//!
//! The forest height `tan 80° / 2` is irrational. A rational height just below
//! it gives a smaller forest: every placement of the small forest is one of the
//! real forest, so a lower bound proved for it holds for the real one.
//! Directions are Pythagorean (`a² + b² = 1` with `a, b` rational), so placed
//! forests and their exit half-planes stay exactly rational.

use std::f64::consts::{FRAC_PI_2, PI};

use num_bigint::BigInt;
use num_rational::BigRational;
use num_traits::{One, Signed, ToPrimitive, Zero};

use crate::escape::Placement;
use crate::geometry::{HalfPlane, Point, Triangle};

pub type Rational = BigRational;

/// Denominator of rounded start coordinates.
const START_DENOMINATOR: i64 = 1_000_000_000;
/// Denominator of `tan(θ/2)` for Pythagorean directions.
const HALF_ANGLE_DENOMINATOR: i64 = 1_000_000;
/// Denominator of the forest height, rounded down.
const HEIGHT_DENOMINATOR: i64 = 1_000_000_000;
/// Denominator of rounded multipliers.
const MULTIPLIER_DENOMINATOR: i64 = 1_000_000_000_000;
/// Relative shrink of multipliers, absorbing rounding before the exact check.
const MULTIPLIER_SAFETY: f64 = 1e-9;
/// Pull towards the incenter applied to a rounded start that left the forest.
const INWARD_PULL: f64 = 1e-6;
const MAX_INWARD_PULLS: usize = 64;

fn round_to(value: f64, denominator: i64, rounding: fn(f64) -> f64) -> Rational {
    let scaled = rounding(value * denominator as f64);
    Rational::new(BigInt::from(scaled as i128), BigInt::from(denominator))
}

/// Largest multiple of `1/denominator` not above `value`.
#[must_use]
pub fn rational_below(value: f64, denominator: i64) -> Rational {
    round_to(value, denominator, f64::floor)
}

/// Multiple of `1/denominator` closest to `value`.
#[must_use]
pub fn rational_nearest(value: f64, denominator: i64) -> Rational {
    round_to(value, denominator, f64::round)
}

fn to_float(value: &Rational) -> f64 {
    value.to_f64().unwrap_or(f64::NAN)
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ExactVector {
    pub x: Rational,
    pub y: Rational,
}

impl ExactVector {
    #[must_use]
    pub fn new(x: Rational, y: Rational) -> Self {
        Self { x, y }
    }

    #[must_use]
    pub fn zero() -> Self {
        Self::new(Rational::zero(), Rational::zero())
    }

    #[must_use]
    pub fn dot(&self, other: &Self) -> Rational {
        &self.x * &other.x + &self.y * &other.y
    }

    #[must_use]
    pub fn norm_squared(&self) -> Rational {
        self.dot(self)
    }

    #[must_use]
    pub fn plus(&self, other: &Self) -> Self {
        Self::new(&self.x + &other.x, &self.y + &other.y)
    }

    #[must_use]
    pub fn scaled(&self, factor: &Rational) -> Self {
        Self::new(&self.x * factor, &self.y * factor)
    }

    /// `conj(direction) · self` as complex numbers: the vector seen from a
    /// frame turned by `direction`.
    #[must_use]
    pub fn unrotated(&self, direction: &Self) -> Self {
        Self::new(
            &direction.x * &self.x + &direction.y * &self.y,
            &direction.x * &self.y - &direction.y * &self.x,
        )
    }

    #[must_use]
    pub fn to_point(&self) -> Point {
        Point::new(to_float(&self.x), to_float(&self.y))
    }
}

/// Half-plane `normal · q ≥ offset`; the normal need not be a unit vector.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExactHalfPlane {
    pub normal: ExactVector,
    pub offset: Rational,
}

impl ExactHalfPlane {
    /// Same half-plane with a unit normal, for the floating-point solver.
    #[must_use]
    pub fn to_float(&self) -> HalfPlane {
        let normal = self.normal.to_point();
        let length = normal.norm();
        HalfPlane {
            normal: normal.scaled(1.0 / length),
            offset: to_float(&self.offset) / length,
        }
    }
}

/// Triangle `0 ≤ y`, `2h|x| + y ≤ h` with a rational height `h`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExactForest {
    pub height: Rational,
}

impl ExactForest {
    /// Rational forest just inside the 80-80-20 triangle.
    #[must_use]
    pub fn below_gibbs() -> Self {
        let height = 80.0_f64.to_radians().tan() / 2.0;
        Self {
            height: rational_below(height, HEIGHT_DENOMINATOR),
        }
    }

    #[must_use]
    pub fn contains(&self, point: &ExactVector) -> bool {
        let two = Rational::from_integer(BigInt::from(2));
        !point.y.is_negative() && two * &self.height * point.x.abs() + &point.y <= self.height
    }

    /// Floating-point triangle of the same height, for the search.
    #[must_use]
    pub fn triangle(&self) -> Triangle {
        let base_angle = (2.0 * to_float(&self.height)).atan().to_degrees();
        Triangle::isosceles_from_base_angle(base_angle, 1.0)
            .expect("a positive rational height gives a valid base angle")
    }

    /// Exterior half-planes of the edges in world coordinates, in the order
    /// base, right side, left side.
    fn exterior_half_planes(&self) -> [ExactHalfPlane; 3] {
        let two_height = Rational::from_integer(BigInt::from(2)) * &self.height;
        [
            ExactHalfPlane {
                normal: ExactVector::new(Rational::zero(), -Rational::one()),
                offset: Rational::zero(),
            },
            ExactHalfPlane {
                normal: ExactVector::new(two_height.clone(), Rational::one()),
                offset: self.height.clone(),
            },
            ExactHalfPlane {
                normal: ExactVector::new(-two_height, Rational::one()),
                offset: self.height.clone(),
            },
        ]
    }

    fn inner_point(&self) -> ExactVector {
        ExactVector::new(
            Rational::zero(),
            &self.height / Rational::from_integer(BigInt::from(3)),
        )
    }
}

/// Unit direction `((1 − t²)/(1 + t²), 2t/(1 + t²))` with rational `t` close
/// to `tan(rotation / 2)`; past a quarter turn, the opposite of the direction
/// half a turn away, to keep `t` small.
#[must_use]
pub fn pythagorean_direction(rotation: f64) -> ExactVector {
    let angle = (rotation + PI).rem_euclid(2.0 * PI) - PI;
    let is_flipped = angle.abs() > FRAC_PI_2;
    let reduced = if is_flipped {
        angle - PI.copysign(angle)
    } else {
        angle
    };
    let half_tangent = rational_nearest((reduced / 2.0).tan(), HALF_ANGLE_DENOMINATOR);
    let square = &half_tangent * &half_tangent;
    let denominator = Rational::one() + &square;
    let two = Rational::from_integer(BigInt::from(2));
    let direction = ExactVector::new(
        (Rational::one() - &square) / &denominator,
        two * half_tangent / denominator,
    );
    if is_flipped {
        direction.scaled(&-Rational::one())
    } else {
        direction
    }
}

/// Start in the forest and unit direction, both rational.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExactPlacement {
    pub start: ExactVector,
    pub direction: ExactVector,
}

impl ExactPlacement {
    /// Rational placement close to `placement`, pulled inside `forest` when
    /// rounding pushed its start out.
    #[must_use]
    pub fn approximating(placement: Placement, forest: &ExactForest) -> Self {
        let inner_point = forest.inner_point();
        let keep = rational_nearest(1.0 - INWARD_PULL, START_DENOMINATOR);
        let mut start = ExactVector::new(
            rational_nearest(placement.start.x, START_DENOMINATOR),
            rational_nearest(placement.start.y, START_DENOMINATOR),
        );
        for _ in 0..MAX_INWARD_PULLS {
            if forest.contains(&start) {
                break;
            }
            let offset = ExactVector::new(&start.x - &inner_point.x, &start.y - &inner_point.y);
            start = inner_point.plus(&offset.scaled(&keep));
        }
        Self {
            start,
            direction: pythagorean_direction(placement.rotation),
        }
    }

    #[must_use]
    pub fn is_valid(&self, forest: &ExactForest) -> bool {
        forest.contains(&self.start) && self.direction.norm_squared().is_one()
    }

    /// Exit half-planes in the path frame: the path point `q` lands at
    /// `start + direction · q`, outside the forest iff in one of them.
    #[must_use]
    pub fn exit_half_planes(&self, forest: &ExactForest) -> [ExactHalfPlane; 3] {
        forest
            .exterior_half_planes()
            .map(|exterior| ExactHalfPlane {
                normal: exterior.normal.unrotated(&self.direction),
                offset: &exterior.offset - exterior.normal.dot(&self.start),
            })
    }

    #[must_use]
    pub fn to_float(&self) -> Placement {
        let direction = self.direction.to_point();
        Placement {
            start: self.start.to_point(),
            rotation: direction.y.atan2(direction.x),
        }
    }
}

/// True when `multipliers` prove that a path from the origin meeting the
/// half-planes in order is at least `target` long: they are non-negative,
/// every suffix sum `Σ_{j≥k} λ_j n_j` has norm at most 1, and `Σ λ_k c_k`
/// reaches the target.
#[must_use]
pub fn certificate_holds(
    half_planes: &[ExactHalfPlane],
    multipliers: &[Rational],
    target: &Rational,
) -> bool {
    if half_planes.len() != multipliers.len() || multipliers.iter().any(Signed::is_negative) {
        return false;
    }
    let mut suffix_sum = ExactVector::zero();
    for (half_plane, multiplier) in half_planes.iter().zip(multipliers).rev() {
        suffix_sum = suffix_sum.plus(&half_plane.normal.scaled(multiplier));
        if suffix_sum.norm_squared() > Rational::one() {
            return false;
        }
    }
    let bound: Rational = half_planes
        .iter()
        .zip(multipliers)
        .map(|(half_plane, multiplier)| multiplier * &half_plane.offset)
        .sum();
    bound >= *target
}

/// Rational multipliers for the exact half-planes, from the solver's
/// multipliers for their unit-normal versions, scaled into dual feasibility.
#[must_use]
pub fn rational_multipliers(
    half_planes: &[ExactHalfPlane],
    unit_multipliers: &[f64],
) -> Vec<Rational> {
    let normals: Vec<Point> = half_planes
        .iter()
        .map(|half_plane| half_plane.normal.to_point())
        .collect();
    let multipliers: Vec<f64> = unit_multipliers
        .iter()
        .zip(&normals)
        .map(|(multiplier, normal)| multiplier.max(0.0) / normal.norm())
        .collect();
    let mut suffix_sum = Point::ORIGIN;
    let mut largest_suffix_norm: f64 = 1.0;
    for (normal, multiplier) in normals.iter().zip(&multipliers).rev() {
        suffix_sum = suffix_sum + normal.scaled(*multiplier);
        largest_suffix_norm = largest_suffix_norm.max(suffix_sum.norm());
    }
    let scale = 1.0 / (largest_suffix_norm * (1.0 + MULTIPLIER_SAFETY));
    multipliers
        .iter()
        .map(|multiplier| rational_below(multiplier * scale, MULTIPLIER_DENOMINATOR))
        .collect()
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;
    use crate::escape::placement_grid;

    fn rational(numerator: i64, denominator: i64) -> Rational {
        Rational::new(BigInt::from(numerator), BigInt::from(denominator))
    }

    #[test]
    fn rational_height_lies_just_below_the_real_one() {
        let real = 80.0_f64.to_radians().tan() / 2.0;

        let height = to_float(&ExactForest::below_gibbs().height);

        assert!(height <= real && real - height < 1e-8);
    }

    #[test]
    fn rounded_start_outside_the_forest_is_pulled_back_in() {
        let forest = ExactForest::below_gibbs();
        let apex = Placement {
            start: Point::new(0.0, 80.0_f64.to_radians().tan() / 2.0),
            rotation: 0.0,
        };

        let exact = ExactPlacement::approximating(apex, &forest);

        assert!(exact.is_valid(&forest));
    }

    #[test]
    fn incenter_certificate_proves_the_inradius_and_nothing_more() {
        let forest = ExactForest::below_gibbs();
        let triangle = forest.triangle();
        let placement = ExactPlacement::approximating(
            Placement {
                start: triangle.incenter(),
                rotation: 0.4,
            },
            &forest,
        );
        let base = placement.exit_half_planes(&forest)[0].clone();
        let multiplier = rational_multipliers(std::slice::from_ref(&base), &[1.0]);
        let inradius = triangle.inradius();

        let below = certificate_holds(
            std::slice::from_ref(&base),
            &multiplier,
            &rational_below(inradius - 1e-6, 1_000_000_000),
        );
        let above = certificate_holds(
            std::slice::from_ref(&base),
            &multiplier,
            &rational_below(inradius + 1e-6, 1_000_000_000),
        );

        assert!(below && !above);
    }

    #[test]
    fn negative_multiplier_is_rejected() {
        let half_plane = ExactHalfPlane {
            normal: ExactVector::new(Rational::one(), Rational::zero()),
            offset: -Rational::one(),
        };

        let holds = certificate_holds(&[half_plane], &[rational(-1, 2)], &Rational::zero());

        assert!(!holds);
    }

    #[test]
    fn suffix_sum_longer_than_one_is_rejected() {
        let half_plane = ExactHalfPlane {
            normal: ExactVector::new(Rational::one(), Rational::zero()),
            offset: Rational::one(),
        };

        let holds = certificate_holds(&[half_plane], &[rational(3, 2)], &Rational::one());

        assert!(!holds);
    }

    #[test]
    fn earlier_suffix_sum_longer_than_one_is_rejected() {
        let east = ExactHalfPlane {
            normal: ExactVector::new(Rational::one(), Rational::zero()),
            offset: Rational::one(),
        };
        let north = ExactHalfPlane {
            normal: ExactVector::new(Rational::zero(), Rational::one()),
            offset: Rational::zero(),
        };

        let holds = certificate_holds(
            &[east, north],
            &[Rational::one(), Rational::one()],
            &Rational::zero(),
        );

        assert!(!holds);
    }

    #[test]
    fn mismatched_lengths_are_rejected() {
        let half_plane = ExactHalfPlane {
            normal: ExactVector::new(Rational::one(), Rational::zero()),
            offset: Rational::one(),
        };

        let holds = certificate_holds(&[half_plane], &[], &Rational::zero());

        assert!(!holds);
    }

    #[test]
    fn rational_multipliers_are_feasible_and_nearly_optimal() {
        let half_plane = ExactHalfPlane {
            normal: ExactVector::new(rational(3, 1), rational(4, 1)),
            offset: rational(10, 1),
        };

        let multipliers = rational_multipliers(std::slice::from_ref(&half_plane), &[1.0]);

        assert!(certificate_holds(
            std::slice::from_ref(&half_plane),
            &multipliers,
            &rational(1_999_999, 1_000_000)
        ));
        assert!(!certificate_holds(
            std::slice::from_ref(&half_plane),
            &multipliers,
            &rational(2, 1)
        ));
    }

    #[test]
    fn forest_contains_its_inside_but_not_beyond_an_edge() {
        let forest = ExactForest::below_gibbs();
        let half_height = &forest.height / rational(2, 1);
        let point = |x: Rational, y: Rational| ExactVector::new(x, y);

        assert!(forest.contains(&point(rational(1, 5), half_height.clone())));
        assert!(forest.contains(&point(Rational::zero(), forest.height.clone())));
        assert!(!forest.contains(&point(rational(3, 10), half_height)));
        assert!(!forest.contains(&point(Rational::zero(), rational(-1, 100))));
    }

    #[test]
    fn unrotating_a_vector_by_its_own_direction_lays_it_on_the_x_axis() {
        let vector = ExactVector::new(rational(3, 1), rational(4, 1));
        let direction = ExactVector::new(rational(3, 5), rational(4, 5));

        let unrotated = vector.unrotated(&direction);

        assert_eq!(
            unrotated,
            ExactVector::new(rational(5, 1), Rational::zero())
        );
    }

    #[test]
    fn start_just_outside_is_pulled_in_without_moving_far() {
        let forest = ExactForest::below_gibbs();
        let real_height = 80.0_f64.to_radians().tan() / 2.0;
        let on_right_edge = Placement {
            start: Point::new(0.25, real_height / 2.0),
            rotation: 0.0,
        };

        let exact = ExactPlacement::approximating(on_right_edge, &forest);

        assert!(exact.is_valid(&forest));
        assert!((exact.start.to_point() - on_right_edge.start).norm() < 1e-3);
    }

    #[test]
    fn suffix_sum_of_norm_exactly_one_is_accepted() {
        let half_plane = ExactHalfPlane {
            normal: ExactVector::new(Rational::one(), Rational::zero()),
            offset: Rational::one(),
        };

        let holds = certificate_holds(&[half_plane], &[Rational::one()], &Rational::one());

        assert!(holds);
    }

    #[test]
    fn rational_multipliers_account_for_normal_lengths() {
        let half_planes = [
            ExactHalfPlane {
                normal: ExactVector::new(rational(2, 1), Rational::zero()),
                offset: rational(2, 1),
            },
            ExactHalfPlane {
                normal: ExactVector::new(Rational::zero(), rational(3, 1)),
                offset: rational(3, 1),
            },
        ];

        let multipliers = rational_multipliers(&half_planes, &[1.0, 1.0]);

        assert!(certificate_holds(
            &half_planes,
            &multipliers,
            &rational(1_414_213, 1_000_000)
        ));
    }

    proptest! {
        #[test]
        fn pythagorean_direction_is_exactly_unit_and_close(rotation in -10.0..10.0_f64) {
            let direction = pythagorean_direction(rotation);

            let point = direction.to_point();
            prop_assert!(direction.norm_squared().is_one());
            prop_assert!((point.x - rotation.cos()).abs() < 1e-5);
            prop_assert!((point.y - rotation.sin()).abs() < 1e-5);
        }

        #[test]
        fn pythagorean_direction_keeps_small_denominators(rotation in -10.0..10.0_f64) {
            let direction = pythagorean_direction(rotation);

            let largest = BigInt::from(2_000_000_000_000_i64);
            prop_assert!(*direction.x.denom() <= largest);
            prop_assert!(*direction.y.denom() <= largest);
        }

        #[test]
        fn grid_placements_become_valid_nearby_placements(index in 0usize..200) {
            let forest = ExactForest::below_gibbs();
            let placements = placement_grid(&forest.triangle(), 4, 12);
            let placement = placements[index % placements.len()];

            let exact = ExactPlacement::approximating(placement, &forest);

            let rounded = exact.to_float();
            prop_assert!(exact.is_valid(&forest));
            prop_assert!((rounded.start - placement.start).norm() < 1e-5);
        }

        #[test]
        fn exact_exits_match_the_float_ones(
            index in 0usize..200,
        ) {
            let forest = ExactForest::below_gibbs();
            let triangle = forest.triangle();
            let placements = placement_grid(&triangle, 4, 12);
            let exact = ExactPlacement::approximating(placements[index % placements.len()], &forest);

            let exact_exits = exact.exit_half_planes(&forest).map(|half_plane| half_plane.to_float());
            let float_exits = exact.to_float().exit_half_planes(&triangle);

            for (exact_exit, float_exit) in exact_exits.iter().zip(&float_exits) {
                prop_assert!((exact_exit.normal - float_exit.normal).norm() < 1e-9);
                prop_assert!((exact_exit.offset - float_exit.offset).abs() < 1e-9);
            }
        }
    }
}
