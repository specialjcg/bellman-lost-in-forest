//! Planar primitives: points, rigid motions and triangular forests.

use std::ops::{Add, Sub};

use thiserror::Error;

/// A point (or vector) of the Euclidean plane.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

impl Point {
    pub const ORIGIN: Point = Point { x: 0.0, y: 0.0 };

    #[must_use]
    pub const fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }

    #[must_use]
    pub fn dot(self, other: Point) -> f64 {
        self.x * other.x + self.y * other.y
    }

    #[must_use]
    pub fn norm(self) -> f64 {
        self.dot(self).sqrt()
    }

    #[must_use]
    pub fn scaled(self, factor: f64) -> Point {
        Point::new(self.x * factor, self.y * factor)
    }

    /// Rotates the vector counterclockwise around the origin.
    #[must_use]
    pub fn rotated(self, radians: f64) -> Point {
        let (sine, cosine) = radians.sin_cos();
        Point::new(
            cosine * self.x - sine * self.y,
            sine * self.x + cosine * self.y,
        )
    }
}

impl Add for Point {
    type Output = Point;
    fn add(self, other: Point) -> Point {
        Point::new(self.x + other.x, self.y + other.y)
    }
}

impl Sub for Point {
    type Output = Point;
    fn sub(self, other: Point) -> Point {
        Point::new(self.x - other.x, self.y - other.y)
    }
}

/// The closed half-plane `{q : normal·q ≥ offset}`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HalfPlane {
    pub normal: Point,
    pub offset: f64,
}

impl HalfPlane {
    #[must_use]
    pub fn contains(self, point: Point) -> bool {
        self.normal.dot(point) >= self.offset
    }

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

#[derive(Debug, Error, PartialEq)]
pub enum GeometryError {
    #[error("base angle must lie strictly between 0 and 90 degrees, got {0}")]
    InvalidBaseAngle(f64),
    #[error("base length must be positive and finite, got {0}")]
    InvalidBaseLength(f64),
}

/// A non-degenerate triangle with counterclockwise vertices.
#[derive(Debug, Clone, PartialEq)]
pub struct Triangle {
    vertices: [Point; 3],
}

impl Triangle {
    /// Isosceles triangle whose base lies on the x-axis, centred on the origin.
    ///
    /// # Errors
    /// Fails when the base angle is outside `(0°, 90°)` or the base is not positive.
    pub fn isosceles_from_base_angle(
        base_angle_degrees: f64,
        base_length: f64,
    ) -> Result<Self, GeometryError> {
        if !(base_angle_degrees > 0.0 && base_angle_degrees < 90.0) {
            return Err(GeometryError::InvalidBaseAngle(base_angle_degrees));
        }
        if !(base_length.is_finite() && base_length > 0.0) {
            return Err(GeometryError::InvalidBaseLength(base_length));
        }
        let half_base = base_length / 2.0;
        let apex_height = half_base * base_angle_degrees.to_radians().tan();
        Ok(Self {
            vertices: [
                Point::new(-half_base, 0.0),
                Point::new(half_base, 0.0),
                Point::new(0.0, apex_height),
            ],
        })
    }

    /// The 80-80-20 triangle with shortest side 1, target of this project.
    #[must_use]
    pub fn gibbs_80_80_20() -> Self {
        Self::isosceles_from_base_angle(80.0, 1.0)
            .expect("80 degrees and unit base are valid constants")
    }

    #[must_use]
    pub fn vertices(&self) -> [Point; 3] {
        self.vertices
    }

    /// Edges as `(start, end)` pairs, counterclockwise.
    fn edges(&self) -> impl Iterator<Item = (Point, Point)> + '_ {
        (0..3).map(|index| (self.vertices[index], self.vertices[(index + 1) % 3]))
    }

    #[must_use]
    pub fn side_lengths(&self) -> [f64; 3] {
        let mut lengths = [0.0; 3];
        for (length, (start, end)) in lengths.iter_mut().zip(self.edges()) {
            *length = (end - start).norm();
        }
        lengths
    }

    /// Largest signed distance from `point` to the supporting lines of the edges,
    /// positive outside. Negative means strictly inside, at that depth.
    #[must_use]
    pub fn outside_excess(&self, point: Point) -> f64 {
        self.outward_edge_lines()
            .map(|(outward_normal, point_on_line)| (point - point_on_line).dot(outward_normal))
            .fold(f64::NEG_INFINITY, f64::max)
    }

    /// Each edge as its unit outward normal and a point of its supporting line.
    pub fn outward_edge_lines(&self) -> impl Iterator<Item = (Point, Point)> + '_ {
        self.edges().map(|(start, end)| {
            let direction = end - start;
            let outward_normal =
                Point::new(direction.y, -direction.x).scaled(1.0 / direction.norm());
            (outward_normal, start)
        })
    }

    #[must_use]
    pub fn incenter(&self) -> Point {
        let [opposite_first, opposite_second, opposite_third] = {
            let [ab, bc, ca] = self.side_lengths();
            [bc, ca, ab]
        };
        let perimeter = opposite_first + opposite_second + opposite_third;
        let [first, second, third] = self.vertices;
        (first.scaled(opposite_first)
            + second.scaled(opposite_second)
            + third.scaled(opposite_third))
        .scaled(1.0 / perimeter)
    }

    #[must_use]
    pub fn inradius(&self) -> f64 {
        -self.outside_excess(self.incenter())
    }

    /// Point with barycentric weights `(first, second, third)`, normalised by their sum.
    #[must_use]
    pub fn barycentric_point(&self, weights: [f64; 3]) -> Point {
        let total: f64 = weights.iter().sum();
        self.vertices
            .iter()
            .zip(weights)
            .fold(Point::ORIGIN, |accumulated, (vertex, weight)| {
                accumulated + vertex.scaled(weight / total)
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TOLERANCE: f64 = 1e-12;

    #[test]
    fn pushed_inside_projects_outside_points_and_keeps_inside_ones() {
        let constraint = HalfPlane {
            normal: Point::new(0.0, 2.0),
            offset: 1.0,
        };

        let projected = constraint.pushed_inside(Point::new(3.0, -1.0));
        let untouched = constraint.pushed_inside(Point::new(3.0, 1.0));

        assert!((projected - Point::new(3.0, 0.5)).norm() < 1e-12);
        assert_eq!(untouched, Point::new(3.0, 1.0));
    }

    #[test]
    fn gibbs_triangle_has_unit_base_and_equal_long_sides() {
        let triangle = Triangle::gibbs_80_80_20();

        let [base, right, left] = triangle.side_lengths();

        let expected_long_side = 0.5 / 10f64.to_radians().sin();
        assert!((base - 1.0).abs() < TOLERANCE);
        assert!((right - expected_long_side).abs() < TOLERANCE);
        assert!((left - expected_long_side).abs() < TOLERANCE);
    }

    #[test]
    fn rejects_right_base_angle() {
        let result = Triangle::isosceles_from_base_angle(90.0, 1.0);

        assert_eq!(result, Err(GeometryError::InvalidBaseAngle(90.0)));
    }

    #[test]
    fn outside_excess_is_negative_inside_and_positive_outside() {
        let triangle = Triangle::gibbs_80_80_20();

        let inside = triangle.outside_excess(triangle.incenter());
        let outside = triangle.outside_excess(Point::new(0.0, -1.0));

        assert!(inside < 0.0);
        assert!((outside - 1.0).abs() < TOLERANCE);
    }

    #[test]
    fn rotation_by_quarter_turn_maps_x_axis_to_y_axis() {
        let rotated = Point::new(1.0, 0.0).rotated(std::f64::consts::FRAC_PI_2);

        assert!((rotated - Point::new(0.0, 1.0)).norm() < TOLERANCE);
    }

    #[test]
    fn rotation_by_quarter_turn_maps_y_axis_to_negative_x_axis() {
        let rotated = Point::new(0.0, 1.0).rotated(std::f64::consts::FRAC_PI_2);

        assert!((rotated - Point::new(-1.0, 0.0)).norm() < TOLERANCE);
    }

    #[test]
    fn rejects_zero_base_angle() {
        let result = Triangle::isosceles_from_base_angle(0.0, 1.0);

        assert_eq!(result, Err(GeometryError::InvalidBaseAngle(0.0)));
    }

    #[test]
    fn rejects_obtuse_base_angle() {
        let result = Triangle::isosceles_from_base_angle(120.0, 1.0);

        assert_eq!(result, Err(GeometryError::InvalidBaseAngle(120.0)));
    }

    #[test]
    fn rejects_zero_base_length() {
        let result = Triangle::isosceles_from_base_angle(80.0, 0.0);

        assert_eq!(result, Err(GeometryError::InvalidBaseLength(0.0)));
    }

    #[test]
    fn inradius_equals_area_over_semiperimeter() {
        let triangle = Triangle::gibbs_80_80_20();
        let height = 0.5 * 80f64.to_radians().tan();
        let semiperimeter = triangle.side_lengths().iter().sum::<f64>() / 2.0;

        let inradius = triangle.inradius();

        assert!((inradius - 0.5 * height / semiperimeter).abs() < TOLERANCE);
    }

    #[test]
    fn incenter_sits_on_symmetry_axis_at_inradius_height() {
        let triangle = Triangle::gibbs_80_80_20();
        let height = 0.5 * 80f64.to_radians().tan();
        let semiperimeter = triangle.side_lengths().iter().sum::<f64>() / 2.0;

        let incenter = triangle.incenter();

        assert!((incenter - Point::new(0.0, 0.5 * height / semiperimeter)).norm() < TOLERANCE);
    }

    #[test]
    fn barycentric_weights_are_normalised() {
        let triangle = Triangle::gibbs_80_80_20();
        let [first, _, _] = triangle.vertices();

        let point = triangle.barycentric_point([2.0, 0.0, 0.0]);

        assert!((point - first).norm() < TOLERANCE);
    }

    #[test]
    fn equal_barycentric_weights_give_centroid() {
        let triangle = Triangle::gibbs_80_80_20();
        let height = 0.5 * 80f64.to_radians().tan();

        let point = triangle.barycentric_point([1.0, 1.0, 1.0]);

        assert!((point - Point::new(0.0, height / 3.0)).norm() < TOLERANCE);
    }

    #[test]
    fn outside_excess_above_apex_is_distance_to_long_sides() {
        let triangle = Triangle::gibbs_80_80_20();
        let height = 0.5 * 80f64.to_radians().tan();

        let excess = triangle.outside_excess(Point::new(0.0, height + 1.0));

        assert!((excess - 10f64.to_radians().sin()).abs() < TOLERANCE);
    }
}
