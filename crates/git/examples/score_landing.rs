//! Scores [`workspace_git::landing`] against ports that GitHub recorded, to choose and re-check its two limits (D9).
//!
//! `cargo run --release --example score_landing -- <truth.json> <folder with ui=<repo> backend=<repo>…>`
//! The truth is `docs/design/evidence/landing-truth.json`: change, branch, and whether GitHub links a merged port.

#![allow(clippy::print_stdout, reason = "a measuring program reports on the console")]

use serde::Deserialize;
use std::{collections::BTreeMap, error::Error, path::PathBuf, time::Instant};
use workspace_api::repos::Landing;
use workspace_git::{history, landing::landing};

#[derive(Deserialize)]
struct Truth {
    /// `ui-6674`: repository and pull request.
    id: String,
    #[serde(rename = "b")]
    branch: String,
    truth: String,
}

fn main() -> Result<(), Box<dyn Error>> {
    let mut args = std::env::args().skip(1);
    let file = args.next().ok_or("first argument: the truth file")?;
    let repos: BTreeMap<String, PathBuf> =
        args.filter_map(|arg| arg.split_once('=').map(|(name, path)| (name.to_owned(), PathBuf::from(path)))).collect();
    let truth: Vec<Truth> = serde_json::from_str(&std::fs::read_to_string(file)?)?;

    let start = Instant::now();
    let mut changes = BTreeMap::new();
    for (name, path) in &repos {
        for change in history::merged(path, "main", 5000)? {
            if let Some(number) = change.number {
                changes.entry(format!("{name}-{number}")).or_insert((path, change));
            }
        }
    }
    println!("{} pull requests listed in {:?}", changes.len(), start.elapsed());

    let start = Instant::now();
    let mut table: BTreeMap<(&str, &str), u32> = BTreeMap::new();
    let mut unlisted = Vec::new();
    for row in &truth {
        let Some((path, change)) = changes.get(&row.id) else {
            unlisted.push(row.id.as_str());
            continue;
        };
        let share = landing(path, change, std::slice::from_ref(&row.branch))?[0];
        let verdict = match share.landing() {
            Landing::Landed => "landed",
            Landing::Check => "check",
            Landing::NotThere => "not there",
            Landing::Unknown => "unknown",
        };
        *table.entry((&row.truth, verdict)).or_default() += 1;
        let surprise = matches!((row.truth.as_str(), verdict), ("MERGED", v) if v != "landed")
            || (row.truth != "MERGED" && verdict == "landed");
        if surprise {
            println!("look at {} on {}: recorded {}, rule says {verdict} ({share:?})", row.id, row.branch, row.truth);
        }
    }
    println!("{} rows in {:?}", truth.len(), start.elapsed());
    for ((recorded, verdict), count) in table {
        println!("{recorded:>8} -> {verdict:<10} {count}");
    }
    unlisted.dedup();
    println!("not listed as a change: {unlisted:?}");
    Ok(())
}
