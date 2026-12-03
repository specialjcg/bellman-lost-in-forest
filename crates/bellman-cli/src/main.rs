//! Command-line driver for the 80-80-20 lost-in-a-forest experiments.

mod certificate;
mod local;

use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use bellman_core::counterexample::{SearchConfig, search};
use bellman_core::escape::{Placement, escapes, placement_grid};
use bellman_core::geometry::{Point, Triangle};
use bellman_core::lower_bound::exact::Rational;
use bellman_core::lower_bound::exact::{ExactForest, rational_below};
use bellman_core::lower_bound::proof::ProofLimits;
use bellman_core::lower_bound::rotation_certificate::{self, CertificateNode, RotationCertificate};
use bellman_core::lower_bound::rotations::{
    AtomGrid, RotationLimits, RotationOutcome, RotationReport, cut_atoms, search_grid,
    search_rotations,
};
use bellman_core::lower_bound::search::{SearchLimits, search_lower_bound};
use bellman_core::path::Polyline;
use bellman_core::tight::tight_placements;
use bellman_core::worst_case::{
    margin_at_rotation, tight_rotations, trapping_rotations, worst_case,
};
use certificate::{CertificateRequest, certificate};
use clap::{Parser, Subcommand};
use rayon::prelude::*;
use serde_json::json;

#[derive(Parser)]
#[command(about = "Bellman's lost-in-a-forest problem on the 80-80-20 triangle")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Lower bound by branch and bound over whole rotations (translations eliminated).
    RotationBound {
        /// Lower bound to prove.
        #[arg(long)]
        target: f64,
        /// Maximum number of solved nodes.
        #[arg(long, default_value_t = 100_000)]
        node_budget: usize,
        /// Trapping rotations tried per expansion (strong branching).
        #[arg(long, default_value_t = 1)]
        candidates: usize,
        /// Keep only contact orders a shortest standard path can have.
        #[arg(long)]
        bitonic: bool,
        /// Build a rational certificate on a forest just inside the real one
        /// and check it exactly.
        #[arg(long)]
        exact: bool,
        /// With `--exact`, write the certificate as JSON for the Lean generator.
        #[arg(long)]
        out: Option<PathBuf>,
        /// With `--exact`, use only the multiples of this step, in degrees.
        #[arg(long)]
        atoms_step: Option<f64>,
        /// With `--exact`, use only these rotations, in degrees (comma separated).
        #[arg(long, value_delimiter = ',', conflicts_with = "atoms_step")]
        atoms: Option<Vec<f64>>,
    },
    /// Lower bound restricted to the rotations where Gibbs' path is tight:
    /// does this finite family alone force length 2?
    AtomBound {
        /// Lower bound to prove.
        #[arg(long, default_value_t = 2.0)]
        target: f64,
        /// Maximum number of solved nodes.
        #[arg(long, default_value_t = 100_000)]
        node_budget: usize,
        /// Margin below which a rotation of Gibbs' path counts as tight.
        #[arg(long, default_value_t = 1e-9)]
        tolerance: f64,
        /// Further most trapping rotations of Gibbs' path added to the tight ones.
        #[arg(long, default_value_t = 0)]
        extra: usize,
        /// Keep only contact orders a shortest standard path can have.
        #[arg(long)]
        bitonic: bool,
        /// Start from every multiple of this angle (degrees) instead of Gibbs' rotations.
        #[arg(long)]
        atoms_step: Option<f64>,
        /// With `--atoms-step`, fix the first contact on atom 0 (grid symmetry);
        /// runs a single round.
        #[arg(long)]
        symmetric: bool,
        /// Cutting-plane rounds: each adds the worst rotation of the relaxed path.
        #[arg(long, default_value_t = 1)]
        rounds: usize,
    },
    /// Search a polyline of given length escaping every placement (exact worst case).
    Counterexample {
        /// Number of segments of the polyline.
        #[arg(long, default_value_t = 3)]
        segments: usize,
        /// Total length; below 2 a positive margin refutes Gibbs' conjecture.
        #[arg(long, default_value_t = 1.99)]
        length: f64,
        /// Independent random starts.
        #[arg(long, default_value_t = 256)]
        restarts: usize,
        /// Nelder–Mead iterations per refinement round.
        #[arg(long, default_value_t = 2000)]
        iterations: usize,
        #[arg(long, default_value_t = 1)]
        seed: u64,
    },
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
        /// Refine trapping placements off the grid at every node.
        #[arg(long)]
        deepen: bool,
        /// Tight placements of Gibbs' path added to the grid.
        #[arg(long, default_value_t = 0)]
        tight: usize,
    },
    /// Minimal proof tree of a lower bound, checked in exact arithmetic.
    Certificate {
        /// Lower bound to prove.
        #[arg(long)]
        target: f64,
        /// Barycentric subdivision of the forest for start positions.
        #[arg(long, default_value_t = 6)]
        positions: u32,
        /// Number of evenly spaced rotations.
        #[arg(long, default_value_t = 36)]
        angles: u32,
        /// Tight placements of Gibbs' path added to the grid.
        #[arg(long, default_value_t = 0)]
        tight: usize,
        /// Maximum number of nodes in the tree.
        #[arg(long, default_value_t = 200_000)]
        node_budget: usize,
        /// Most trapped placements tried as branching candidates per node.
        #[arg(long, default_value_t = 3)]
        candidates: usize,
        /// JSON file receiving the tree.
        #[arg(long)]
        out: Option<PathBuf>,
    },
    /// Is Gibbs' path a local minimum? First-order program over vertex
    /// displacements, then random perturbations of decreasing size.
    GibbsLocal {
        /// Pieces each of the two sides is cut into, so perturbations may bend them.
        #[arg(long, default_value_t = 1)]
        pieces: usize,
        /// Random perturbations per size.
        #[arg(long, default_value_t = 10_000)]
        samples: usize,
        #[arg(long, default_value_t = 1)]
        seed: u64,
        /// Margin under which a rotation counts as tight.
        #[arg(long, default_value_t = 1e-9)]
        tolerance: f64,
        /// Trust-region descents per perturbation size.
        #[arg(long, default_value_t = 50)]
        descents: usize,
    },
    /// List the placements where Gibbs' path barely escapes.
    Tight {
        /// Number of distinct placements to report.
        #[arg(long, default_value_t = 20)]
        count: usize,
    },
}

/// Seeds for the tight-placement search.
const TIGHT_SEED_POSITIONS: u32 = 24;
const TIGHT_SEED_ANGLES: u32 = 360;

fn gibbs_tight_placements(
    forest: &Triangle,
    count: usize,
) -> Vec<bellman_core::tight::TightPlacement> {
    let seeds = placement_grid(forest, TIGHT_SEED_POSITIONS, TIGHT_SEED_ANGLES);
    tight_placements(&Polyline::gibbs_conjecture(), forest, &seeds, count)
}

fn tight(count: usize) {
    let forest = Triangle::gibbs_80_80_20();
    for found in gibbs_tight_placements(&forest, count) {
        println!(
            "start ({:+.6}, {:+.6})  rotation {:+.6}  margin {:+.3e}",
            found.placement.start.x,
            found.placement.start.y,
            found.placement.rotation,
            found.margin
        );
    }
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

/// Tight placements of Gibbs' path first, then the grid.
fn search_placements(forest: &Triangle, grid: (u32, u32), tight_count: usize) -> Vec<Placement> {
    let (positions, angles) = grid;
    let mut placements: Vec<_> = gibbs_tight_placements(forest, tight_count)
        .into_iter()
        .map(|found| found.placement)
        .collect();
    placements.extend(placement_grid(forest, positions, angles));
    placements
}

fn lower_bound(grid: (u32, u32), tight_count: usize, limits: SearchLimits) -> Result<()> {
    let forest = Triangle::gibbs_80_80_20();
    let placements = search_placements(&forest, grid, tight_count);
    let report = search_lower_bound(&forest, &placements, limits)?;
    println!(
        "placements:      {} (grid) -> {} (final)",
        placements.len(),
        report.placement_count
    );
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

fn counterexample(config: &SearchConfig) {
    let found = search(&Triangle::gibbs_80_80_20(), config);
    let waypoints: Vec<String> = found.path.vertices()[1..]
        .iter()
        .map(|vertex| format!("{:.12},{:.12}", vertex.x, vertex.y))
        .collect();
    println!(
        "segments {} length {:.6} margin {:+.3e} at rotation {:.6} rad",
        config.segments, config.length, found.worst.margin, found.worst.rotation
    );
    println!("waypoints: {}", waypoints.join(";"));
}

fn rotation_bound(limits: RotationLimits) -> Result<()> {
    let forest = Triangle::gibbs_80_80_20();
    let report = search_rotations(&forest, limits)?;
    print_rotation_report(&report, &forest);
    Ok(())
}

/// Minimal angle between two atoms, so one tight rotation is not counted twice.
const ATOM_SEPARATION: f64 = 1e-6;

struct AtomOptions {
    tolerance: f64,
    extra: usize,
    rounds: usize,
    atoms_step: Option<f64>,
    symmetric: bool,
}

/// Grid of every multiple of `step` degrees, which must divide a full turn.
fn atom_grid(step: f64) -> Result<AtomGrid> {
    let count = (360.0 / step).round();
    if (count * step - 360.0).abs() > 1e-9 {
        bail!("--atoms-step {step} does not divide 360");
    }
    AtomGrid::new(count as usize).context("--atoms-step gives an empty grid")
}

fn symmetric_grid_bound(limits: RotationLimits, step: f64) -> Result<()> {
    let forest = Triangle::gibbs_80_80_20();
    let grid = atom_grid(step)?;
    println!(
        "grid {} atoms, first contact fixed on atom 0",
        grid.atoms().len()
    );
    let report = search_grid(&forest, &grid, limits)?;
    print_rotation_report(&report, &forest);
    Ok(())
}

fn initial_atoms(gibbs: &Polyline, forest: &Triangle, options: &AtomOptions) -> Vec<f64> {
    if let Some(step) = options.atoms_step {
        let count = (360.0 / step).round() as usize;
        return (0..count)
            .map(|index| (index as f64 * step).to_radians())
            .collect();
    }
    let tight_count = tight_rotations(gibbs, forest, options.tolerance, ATOM_SEPARATION).len();
    trapping_rotations(gibbs, forest, tight_count + options.extra, ATOM_SEPARATION)
        .iter()
        .map(|case| case.rotation)
        .collect()
}

fn atom_bound(limits: RotationLimits, options: &AtomOptions) -> Result<()> {
    if options.symmetric {
        let step = options
            .atoms_step
            .context("--symmetric needs --atoms-step")?;
        return symmetric_grid_bound(limits, step);
    }
    let forest = Triangle::gibbs_80_80_20();
    let gibbs = Polyline::gibbs_conjecture();
    let atoms = initial_atoms(&gibbs, &forest, options);
    println!("atoms {} (Gibbs margin at each)", atoms.len());
    for rotation in &atoms {
        println!(
            "  {:10.6}° margin {:+.3e}",
            rotation.to_degrees(),
            margin_at_rotation(&gibbs, &forest, *rotation)
        );
    }
    let history = cut_atoms(&forest, &atoms, limits, options.rounds)?;
    for (index, round) in history.iter().enumerate() {
        let added = round.worst.map_or_else(
            || "stop".to_owned(),
            |case| {
                format!(
                    "add {:.6}° (margin {:+.3e})",
                    case.rotation.to_degrees(),
                    case.margin
                )
            },
        );
        println!(
            "round {index:3} atoms {:3} bound {:.9} nodes {:7} {added}",
            round.atoms.len(),
            round.report.bound,
            round.report.nodes
        );
    }
    if let Some(last) = history.last() {
        print_rotation_report(&last.report, &forest);
    }
    Ok(())
}

fn print_rotation_report(report: &RotationReport, forest: &Triangle) {
    let outcome = match &report.outcome {
        RotationOutcome::Proved => "proved".to_owned(),
        RotationOutcome::Escapes(path) | RotationOutcome::Exhausted(path) => {
            let worst = worst_case(path, forest);
            format!(
                "{} path length {:.9} worst margin {:+.3e}\nwaypoints {:?}",
                if matches!(report.outcome, RotationOutcome::Escapes(_)) {
                    "ESCAPES"
                } else {
                    "exhausted"
                },
                path.length(),
                worst.margin,
                path.vertices()
            )
        }
    };
    println!(
        "outcome {}\nbound {:.9} nodes {} rotations {}",
        outcome,
        report.bound,
        report.nodes,
        report.rotations.len()
    );
}

/// Denominator of the exact target, rounded down from the requested one.
const EXACT_TARGET_DENOMINATOR: i64 = 1_000_000;

fn exact_rotation_bound(
    limits: RotationLimits,
    atoms: Option<Vec<f64>>,
    output: Option<&Path>,
) -> Result<()> {
    let forest = ExactForest::below_gibbs();
    let target = rational_below(limits.target, EXACT_TARGET_DENOMINATOR);
    let certificate = match atoms {
        Some(atoms) => rotation_certificate::build_from_atoms(&forest, &atoms, limits)?,
        None => rotation_certificate::build(&forest, limits)?,
    };
    println!(
        "certificate nodes {} leaves {} rotations {}",
        certificate.nodes.len(),
        certificate.leaf_count(),
        certificate.directions.len()
    );
    rotation_certificate::verify(&certificate, &forest, &target)?;
    println!("exact bound {target} verified");
    if let Some(output) = output {
        let text =
            serde_json::to_string(&rotation_certificate_json(&certificate, &forest, &target)?)?;
        fs::write(output, text).with_context(|| format!("writing {}", output.display()))?;
        println!("written {}", output.display());
    }
    Ok(())
}

fn rotation_certificate_json(
    certificate: &RotationCertificate,
    forest: &ExactForest,
    target: &Rational,
) -> Result<serde_json::Value> {
    let sequences = rotation_certificate::node_sequences(certificate, forest)?;
    let directions: Vec<serde_json::Value> = certificate
        .directions
        .iter()
        .map(|direction| json!([direction.x.to_string(), direction.y.to_string()]))
        .collect();
    let nodes: Vec<serde_json::Value> = certificate
        .nodes
        .iter()
        .zip(&sequences)
        .map(|(node, sequence)| {
            let visits: Vec<[usize; 2]> = sequence
                .iter()
                .map(|contact| [contact.constraint, contact.edge])
                .collect();
            match node {
                CertificateNode::Branch {
                    constraint,
                    children,
                } => json!({ "branch": constraint, "children": children, "visits": visits }),
                CertificateNode::Leaf { multipliers } => json!({
                    "multipliers": multipliers
                        .iter()
                        .map(|(constraint, multiplier)| json!([constraint, multiplier.to_string()]))
                        .collect::<Vec<_>>(),
                    "visits": visits,
                }),
            }
        })
        .collect();
    Ok(json!({
        "height": forest.height.to_string(),
        "target": target.to_string(),
        "directions": directions,
        "nodes": nodes,
        "bitonic": certificate.bitonic,
    }))
}

fn main() -> Result<()> {
    match Cli::parse().command {
        Command::RotationBound {
            target,
            node_budget,
            candidates,
            bitonic,
            exact,
            out,
            atoms_step,
            atoms,
        } => {
            let limits = RotationLimits {
                target,
                node_budget,
                candidates,
                bitonic,
            };
            if exact {
                let atoms = match (atoms, atoms_step) {
                    (Some(degrees), _) => {
                        Some(degrees.iter().map(|degree| degree.to_radians()).collect())
                    }
                    (None, Some(step)) => Some(atom_grid(step)?.atoms()),
                    (None, None) => None,
                };
                exact_rotation_bound(limits, atoms, out.as_deref())
            } else {
                rotation_bound(limits)
            }
        }
        Command::AtomBound {
            target,
            node_budget,
            tolerance,
            extra,
            bitonic,
            rounds,
            atoms_step,
            symmetric,
        } => atom_bound(
            RotationLimits {
                target,
                node_budget,
                candidates: 1,
                bitonic,
            },
            &AtomOptions {
                tolerance,
                extra,
                rounds,
                atoms_step,
                symmetric,
            },
        ),
        Command::Counterexample {
            segments,
            length,
            restarts,
            iterations,
            seed,
        } => {
            counterexample(&SearchConfig {
                segments,
                length,
                restarts,
                iterations,
                seed,
            });
            Ok(())
        }
        Command::GibbsLocal {
            pieces,
            samples,
            seed,
            tolerance,
            descents,
        } => local::gibbs_local(&local::LocalRequest {
            pieces,
            samples,
            seed,
            tolerance,
            descents,
        }),
        Command::Tight { count } => {
            tight(count);
            Ok(())
        }
        Command::Check {
            waypoints,
            positions,
            angles,
        } => check(waypoints.as_deref(), positions, angles),
        Command::Certificate {
            target,
            positions,
            angles,
            tight,
            node_budget,
            candidates,
            out,
        } => certificate(CertificateRequest {
            placements: search_placements(
                &ExactForest::below_gibbs().triangle(),
                (positions, angles),
                tight,
            ),
            target,
            limits: ProofLimits {
                node_budget,
                branching_candidates: candidates,
            },
            output: out.as_deref(),
        }),
        Command::LowerBound {
            positions,
            angles,
            upper_bound,
            node_budget,
            tight,
            deepen,
        } => lower_bound(
            (positions, angles),
            tight,
            SearchLimits {
                upper_bound,
                node_budget,
                deepen,
            },
        ),
    }
}
