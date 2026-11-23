//! `certificate` command: a minimal proof tree, checked exactly and exported.

use std::fs;
use std::path::Path;

use anyhow::{Context, Result, bail};
use bellman_core::escape::Placement;
use bellman_core::lower_bound::exact::{ExactForest, ExactPlacement, Rational, rational_below};
use bellman_core::lower_bound::proof::{ProofLimits, ProofTree, ProveOutcome, Step, prove, verify};
use serde_json::{Value, json};

/// Denominator of the target bound.
const TARGET_DENOMINATOR: i64 = 1_000_000;

pub struct CertificateRequest<'output> {
    pub placements: Vec<Placement>,
    pub target: f64,
    pub limits: ProofLimits,
    pub output: Option<&'output Path>,
}

pub fn certificate(request: CertificateRequest) -> Result<()> {
    let forest = ExactForest::below_gibbs();
    let placements: Vec<ExactPlacement> = request
        .placements
        .into_iter()
        .map(|placement| ExactPlacement::approximating(placement, &forest))
        .collect();
    let target = rational_below(request.target, TARGET_DENOMINATOR);
    let tree = match prove(&forest, placements, &target, request.limits)? {
        ProveOutcome::Proved(tree) => tree,
        ProveOutcome::Escaped { waypoints } => {
            let points: Vec<String> = waypoints
                .iter()
                .map(|waypoint| format!("{:.6},{:.6}", waypoint.x, waypoint.y))
                .collect();
            bail!(
                "a shorter path escapes every placement: {}",
                points.join(";")
            )
        }
        ProveOutcome::BudgetExhausted => bail!("node budget exhausted before closing the tree"),
    };
    verify(&tree).context("exact verification failed")?;
    let branches = tree
        .nodes
        .iter()
        .filter(|node| matches!(node.step, Step::Branch { .. }))
        .count();
    let used_placements = used_placement_count(&tree);
    println!(
        "target:          {} (exact {})",
        request.target, tree.target
    );
    println!("height:          {}", tree.forest.height);
    println!(
        "nodes:           {} ({branches} branch, {} closed)",
        tree.nodes.len(),
        tree.nodes.len() - branches
    );
    println!(
        "placements used: {used_placements} of {}",
        tree.placements.len()
    );
    println!(
        "depth:           {}",
        tree.nodes
            .iter()
            .map(|node| node.visits.len())
            .max()
            .unwrap_or(0)
    );
    println!("exact check:     ok");
    if let Some(output) = request.output {
        let text = serde_json::to_string(&to_json(&tree))?;
        fs::write(output, text).with_context(|| format!("writing {}", output.display()))?;
        println!("written:         {}", output.display());
    }
    Ok(())
}

fn used_placement_count(tree: &ProofTree) -> usize {
    let mut used: Vec<usize> = tree
        .nodes
        .iter()
        .filter_map(|node| match node.step {
            Step::Branch { placement } => Some(placement),
            Step::Closed { .. } => None,
        })
        .collect();
    used.sort_unstable();
    used.dedup();
    used.len()
}

fn rational(value: &Rational) -> Value {
    Value::String(value.to_string())
}

fn to_json(tree: &ProofTree) -> Value {
    let placements: Vec<Value> = tree
        .placements
        .iter()
        .map(|placement| {
            json!({
                "start": [rational(&placement.start.x), rational(&placement.start.y)],
                "direction": [rational(&placement.direction.x), rational(&placement.direction.y)],
            })
        })
        .collect();
    let nodes: Vec<Value> = tree
        .nodes
        .iter()
        .map(|node| {
            let visits: Vec<Value> = node
                .visits
                .iter()
                .map(|visit| json!([visit.placement, visit.edge]))
                .collect();
            match &node.step {
                Step::Closed { multipliers } => json!({
                    "visits": visits,
                    "multipliers": multipliers.iter().map(rational).collect::<Vec<_>>(),
                }),
                Step::Branch { placement } => json!({ "visits": visits, "branch": placement }),
            }
        })
        .collect();
    json!({
        "height": rational(&tree.forest.height),
        "target": rational(&tree.target),
        "placements": placements,
        "nodes": nodes,
    })
}
