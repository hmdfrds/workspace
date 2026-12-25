//! The design itself, as far as a program can check it (C5) (`docs/ARCHITECTURE.md`): which part may use which, that
//! every file says what it is for, and that every decision and requirement named in the code is written down.

#![allow(clippy::unwrap_used, clippy::panic, reason = "clippy only lets these pass inside a #[test] function")]

use serde_json::Value;
use std::{
    collections::{BTreeMap, BTreeSet},
    path::{Path, PathBuf},
    process::Command,
};

/// Which of our crates each one may use. An arrow that is missing here is a decision and not a small change.
const MAY_USE: [(&str, &[&str]); 6] = [
    ("workspace-api", &[]),
    ("workspace-git", &["workspace-api"]),
    ("workspace-store", &["workspace-api"]),
    ("workspace-backend", &["workspace-api", "workspace-git", "workspace-store"]),
    ("workspace-window", &["workspace-api"]),
    ("workspace-testing", &["workspace-api"]),
];

/// What the window must not contain, not even through a library: storage and git are the backend's (D1).
const NOT_IN_THE_WINDOW: [&str; 5] = ["workspace-git", "workspace-store", "rusqlite", "libsqlite3-sys", "ureq"];

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).ancestors().nth(2).unwrap().to_owned()
}

/// Every package, with the packages it is built from. Those that only its tests need are left out.
fn packages() -> BTreeMap<String, BTreeSet<String>> {
    let out = Command::new(env!("CARGO"))
        .args(["metadata", "--format-version", "1", "--offline"])
        .current_dir(root())
        .output()
        .unwrap();
    let all: Value = serde_json::from_slice(&out.stdout).unwrap();
    let names: BTreeMap<_, _> = all["packages"]
        .as_array()
        .unwrap()
        .iter()
        .map(|package| (package["id"].as_str().unwrap(), package["name"].as_str().unwrap()))
        .collect();
    let is_built_in =
        |dep: &&Value| dep["dep_kinds"].as_array().unwrap().iter().any(|kind| kind["kind"].as_str() != Some("dev"));
    let mut packages: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for node in all["resolve"]["nodes"].as_array().unwrap() {
        let uses = node["deps"].as_array().unwrap().iter().filter(is_built_in);
        let uses = uses.map(|dep| names[dep["pkg"].as_str().unwrap()].to_owned());
        // Two versions of a library count as one: what matters here is that it is there.
        packages.entry(names[node["id"].as_str().unwrap()].to_owned()).or_default().extend(uses);
    }
    packages
}

#[test]
fn the_arrows_between_the_parts_are_the_ones_that_were_decided() {
    let packages = packages();
    let ours: BTreeMap<_, _> = packages.iter().filter(|(name, _)| name.starts_with("workspace-")).collect();
    assert_eq!(ours.len(), MAY_USE.len(), "a new crate needs its place in the design: {:?}", ours.keys());
    for (name, may_use) in MAY_USE {
        let uses: Vec<_> = packages[name].iter().filter(|other| other.starts_with("workspace-")).collect();
        assert_eq!(uses, may_use, "{name}");
    }

    let (mut in_the_window, mut next) = (BTreeSet::new(), vec!["workspace-window".to_owned()]);
    while let Some(name) = next.pop() {
        if in_the_window.insert(name.clone()) {
            next.extend(packages[&name].iter().cloned());
        }
    }
    assert!(in_the_window.len() > 100, "the tree was read");
    for name in NOT_IN_THE_WINDOW {
        assert!(!in_the_window.contains(name), "{name} is in the window");
    }
}

fn files(folder: &Path, found: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            files(&path, found);
        } else {
            found.push(path);
        }
    }
}

/// `D1`, `R12`, `L1`, `C2`: a decision, a requirement, a later one, or a limit.
fn marks(text: &str) -> BTreeSet<String> {
    let is_mark = |word: &&str| {
        let number = word.strip_prefix(['D', 'R', 'L', 'C']);
        number.is_some_and(|number| (1..3).contains(&number.len()) && number.bytes().all(|b| b.is_ascii_digit()))
    };
    text.split(|c: char| !c.is_ascii_alphanumeric()).filter(is_mark).map(str::to_owned).collect()
}

#[test]
fn every_file_says_what_it_is_for_and_every_mark_leads_to_a_reason() {
    let mut paths = Vec::new();
    files(&root().join("crates"), &mut paths);
    let mut named = BTreeSet::new();
    for path in &paths {
        let Ok(text) = std::fs::read_to_string(path) else { continue };
        if path.extension().is_some_and(|kind| kind == "rs") {
            let header: String = text.lines().take_while(|line| line.starts_with("//!")).collect();
            assert!(
                !marks(&header).is_empty(),
                "{} does not say what it is for (`//!`, with its D or R)",
                path.display()
            );
        }
        named.extend(marks(&text));
    }
    let docs = root().join("docs");
    let read = |name: &str| std::fs::read_to_string(docs.join(name)).unwrap();
    let is_row = |line: &&str| line.starts_with("| ");
    let first_cell = |line: &str| line.split('|').nth(1).unwrap_or_default().trim().to_owned();
    let written: BTreeSet<_> = [read("REQUIREMENTS.md"), read("ARCHITECTURE.md")]
        .iter()
        .flat_map(|text| text.lines().filter(is_row).map(first_cell).collect::<Vec<_>>())
        .collect();
    let unknown: Vec<_> = named.difference(&written).collect();
    assert!(unknown.is_empty(), "named in the code and written nowhere: {unknown:?}");
    // The other way round for what is built: a requirement that no file names is not built, or nobody can find it.
    let is_built = |mark: &&String| marks(mark).contains(*mark) && !mark.starts_with(['C', 'L']);
    let lost: Vec<_> = written.iter().filter(is_built).filter(|mark| !named.contains(*mark)).collect();
    assert!(lost.is_empty(), "written down and named in no file: {lost:?}");
}
