//! Candidate escape paths.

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
