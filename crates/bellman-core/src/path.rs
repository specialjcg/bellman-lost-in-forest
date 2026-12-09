//! Candidate escape paths.

use std::num::NonZeroUsize;

use thiserror::Error;

use crate::geometry::Point;

#[derive(Debug, Error, PartialEq)]
pub enum PathError {
    #[error("a path needs at least one vertex after the start")]
    Empty,
    #[error("vertex {0} has a non-finite coordinate")]
    NonFinite(usize),
}

/// Polygonal path starting at the hiker's position, the origin.
#[derive(Debug, Clone, PartialEq)]
pub struct Polyline {
    vertices: Vec<Point>,
}

impl Polyline {
    /// Builds a path through `waypoints`, the origin being prepended implicitly.
    ///
    /// # Errors
    /// Fails on an empty waypoint list or on a non-finite coordinate.
    pub fn from_origin(waypoints: &[Point]) -> Result<Self, PathError> {
        if waypoints.is_empty() {
            return Err(PathError::Empty);
        }
        if let Some(index) = waypoints
            .iter()
            .position(|waypoint| !(waypoint.x.is_finite() && waypoint.y.is_finite()))
        {
            return Err(PathError::NonFinite(index));
        }
        let mut vertices = Vec::with_capacity(waypoints.len() + 1);
        vertices.push(Point::ORIGIN);
        vertices.extend_from_slice(waypoints);
        Ok(Self { vertices })
    }

    /// Gibbs' conjectured optimum for 80-80-20: two unit sides of an equilateral triangle.
    #[must_use]
    pub fn gibbs_conjecture() -> Self {
        let third_vertex = Point::new(0.5, 3f64.sqrt() / 2.0);
        Self::from_origin(&[Point::new(1.0, 0.0), third_vertex])
            .expect("constant waypoints are finite and non-empty")
    }

    /// The same trace with every segment cut into `pieces` equal parts, so a
    /// perturbation may bend a segment and not only move its ends.
    #[must_use]
    pub fn subdivided(&self, pieces: NonZeroUsize) -> Self {
        let count = pieces.get();
        let mut vertices = vec![Point::ORIGIN];
        for segment in self.vertices.windows(2) {
            let step = (segment[1] - segment[0]).scaled(1.0 / count as f64);
            vertices.extend((1..count).map(|index| segment[0] + step.scaled(index as f64)));
            vertices.push(segment[1]);
        }
        Self { vertices }
    }

    /// The path stretched by `factor` from its start.
    #[must_use]
    pub fn scaled(&self, factor: f64) -> Self {
        Self {
            vertices: self
                .vertices
                .iter()
                .map(|vertex| vertex.scaled(factor))
                .collect(),
        }
    }

    /// Every vertex after the start moved by `step` times its displacement;
    /// missing displacements leave their vertex in place.
    #[must_use]
    pub fn displaced(&self, displacements: &[Point], step: f64) -> Self {
        let mut vertices = self.vertices.clone();
        for (vertex, displacement) in vertices.iter_mut().skip(1).zip(displacements) {
            *vertex = *vertex + displacement.scaled(step);
        }
        Self { vertices }
    }

    #[must_use]
    pub fn vertices(&self) -> &[Point] {
        &self.vertices
    }

    #[must_use]
    pub fn length(&self) -> f64 {
        self.vertices
            .windows(2)
            .map(|segment| (segment[1] - segment[0]).norm())
            .sum()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gibbs_conjecture_has_length_two() {
        let path = Polyline::gibbs_conjecture();

        let length = path.length();

        assert!((length - 2.0).abs() < 1e-12);
    }

    #[test]
    fn subdividing_keeps_the_trace_and_multiplies_the_segments() {
        let path = Polyline::gibbs_conjecture();

        let finer = path.subdivided(NonZeroUsize::new(3).expect("three is positive"));

        assert_eq!(finer.vertices().len(), 7);
        assert!((finer.length() - path.length()).abs() < 1e-12);
        assert_eq!(finer.vertices()[3], path.vertices()[1]);
    }

    #[test]
    fn displacing_moves_every_vertex_but_the_start() {
        let path = Polyline::gibbs_conjecture();
        let displacements = [Point::new(1.0, 2.0), Point::new(-1.0, 0.5)];

        let moved = path.displaced(&displacements, 0.1);

        assert_eq!(moved.vertices()[0], Point::ORIGIN);
        assert!((moved.vertices()[1] - Point::new(1.1, 0.2)).norm() < 1e-12);
        assert!(
            (moved.vertices()[2] - (path.vertices()[2] + Point::new(-0.1, 0.05))).norm() < 1e-12
        );
    }

    #[test]
    fn scaling_multiplies_every_vertex_and_the_length() {
        let path = Polyline::gibbs_conjecture();

        let larger = path.scaled(1.5);

        assert!((larger.length() - 3.0).abs() < 1e-12);
        assert!((larger.vertices()[1] - Point::new(1.5, 0.0)).norm() < 1e-12);
    }

    #[test]
    fn rejects_empty_waypoints() {
        let result = Polyline::from_origin(&[]);

        assert_eq!(result, Err(PathError::Empty));
    }

    #[test]
    fn rejects_non_finite_waypoint() {
        let result = Polyline::from_origin(&[Point::new(1.0, 0.0), Point::new(f64::NAN, 0.0)]);

        assert_eq!(result, Err(PathError::NonFinite(1)));
    }
}
