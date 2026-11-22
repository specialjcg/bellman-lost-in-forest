//! Command-line driver for the 80-80-20 lost-in-a-forest experiments.

use anyhow::{Context, Result, bail};
use bellman_core::escape::{escapes, placement_grid};
use bellman_core::geometry::{Point, Triangle};
use bellman_core::lower_bound::search::{SearchLimits, search_lower_bound};
use bellman_core::path::Polyline;
use clap::{Parser, Subcommand};
use rayon::prelude::*;

#[derive(Parser)]
#[command(about = "Bellman's lost-in-a-forest problem on the 80-80-20 triangle")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Check a path against a grid of placements of the forest.
    Check {
        /// Waypoints after the origin, "x,y;x,y;...". Defaults to Gibbs' conjecture.
        #[arg(long)]
        waypoints: Option<String>,
        /// Barycentric subdivision of the forest for start positions.
        #[arg(long, default_value_t = 60)]
        positions: u32,
        /// Number of evenly spaced rotations.
        #[arg(long, default_value_t = 720)]
        angles: u32,
    },
    /// Certified lower bound by branch and bound over a placement grid.
    LowerBound {
        /// Barycentric subdivision of the forest for start positions.
        #[arg(long, default_value_t = 6)]
        positions: u32,
        /// Number of evenly spaced rotations.
        #[arg(long, default_value_t = 36)]
        angles: u32,
        /// Known escape length used for pruning (Gibbs' conjecture by default).
        #[arg(long, default_value_t = 2.0)]
        upper_bound: f64,
        /// Maximum number of explored nodes.
        #[arg(long, default_value_t = 100_000)]
        node_budget: usize,
    },
}

fn parse_waypoints(text: &str) -> Result<Vec<Point>> {
    text.split(';')
        .map(|pair| {
            let Some((x_text, y_text)) = pair.split_once(',') else {
                bail!("waypoint {pair:?} is not of the form x,y");
            };
            let x = x_text
                .trim()
                .parse()
                .with_context(|| format!("bad x in {pair:?}"))?;
            let y = y_text
                .trim()
                .parse()
                .with_context(|| format!("bad y in {pair:?}"))?;
            Ok(Point::new(x, y))
        })
        .collect()
}

fn check(waypoints: Option<&str>, positions: u32, angles: u32) -> Result<()> {
    let path = match waypoints {
        Some(text) => Polyline::from_origin(&parse_waypoints(text)?)?,
        None => Polyline::gibbs_conjecture(),
    };
    let forest = Triangle::gibbs_80_80_20();
    let placements = placement_grid(&forest, positions, angles);
    println!("path length: {:.12}", path.length());
    println!("placements:  {}", placements.len());
    match placements
        .par_iter()
        .find_any(|placement| !escapes(&path, &forest, **placement))
    {
        Some(placement) => println!(
            "TRAPPED at start ({:.6}, {:.6}), rotation {:.6} rad",
            placement.start.x, placement.start.y, placement.rotation
        ),
        None => println!("escapes every placement of the grid"),
    }
    Ok(())
}

fn lower_bound(positions: u32, angles: u32, limits: SearchLimits) -> Result<()> {
    let forest = Triangle::gibbs_80_80_20();
    let placements = placement_grid(&forest, positions, angles);
    let report = search_lower_bound(&forest, &placements, limits)?;
    println!("placements:      {}", placements.len());
    println!("explored nodes:  {}", report.explored_nodes);
    println!("exhaustive:      {}", report.is_exhaustive);
    println!("certified bound: {:.9}", report.certified_bound);
    if report.best_length.is_finite() {
        let waypoints: Vec<String> = report
            .best_waypoints
            .iter()
            .map(|waypoint| format!("{:.6},{:.6}", waypoint.x, waypoint.y))
            .collect();
        println!(
            "best discrete:   {:.9}  waypoints {}",
            report.best_length,
            waypoints.join(";")
        );
    } else {
        println!("best discrete:   none below the upper bound");
    }
    Ok(())
}

fn main() -> Result<()> {
    match Cli::parse().command {
        Command::Check {
            waypoints,
            positions,
            angles,
        } => check(waypoints.as_deref(), positions, angles),
        Command::LowerBound {
            positions,
            angles,
            upper_bound,
            node_budget,
        } => lower_bound(
            positions,
            angles,
            SearchLimits {
                upper_bound,
                node_budget,
            },
        ),
    }
}
