//! Asked by git before a push that an AI started (R12): stops it when a risky change in it was not read by Firda, or
//! when it would take commits off a branch that others use too.
//!
//! It stops mistakes, not intent: `git push --no-verify` goes around it, as around every hook. Only branch protection
//! on the server is a lock. The hook itself is written by [`crate::opencode::setup`].

use crate::{app::App, features::repos};
use std::{io::BufRead, path::Path, process::ExitCode, sync::Arc};
use workspace_api::repos::RiskKind;

pub fn run(app: &Arc<App>, _url: &str) -> Result<ExitCode, String> {
    let repo = repos::repo_at(app, Path::new(".")).map_err(|refusal| refusal.to_string())?;
    let (mut stopped, mut losing) = (Vec::new(), Vec::new());
    for line in std::io::stdin().lock().lines() {
        let line = line.map_err(|error| error.to_string())?;
        // "<local name> <local commit> <remote name> <remote commit>" (githooks, pre-push).
        let fields: Vec<_> = line.split(' ').collect();
        let [_, local, branch, remote] = fields[..] else { continue };
        let commit = Some(local).filter(|commit| !is_none(commit));
        let known = Some(remote).filter(|commit| !is_none(commit));
        if let Some(known) = known
            && repos::loses_work(app, &repo, branch, commit, known).map_err(|refusal| refusal.to_string())?
        {
            losing.push(branch.trim_start_matches("refs/heads/").to_owned());
        } else if let Some(commit) = commit {
            stopped.extend(repos::unread(app, &repo, commit, known).map_err(|refusal| refusal.to_string())?);
        }
    }
    if !losing.is_empty() {
        eprintln!("This push was stopped. It takes commits away from {}, which others use too.", losing.join(", "));
        eprintln!("Fetch first and put your work on top. Only Firda rewrites or deletes such a branch.");
        return Ok(ExitCode::FAILURE);
    }
    if stopped.is_empty() {
        return Ok(ExitCode::SUCCESS);
    }
    eprintln!("This push was stopped. Firda has to read it first, in the workspace under Changes:");
    for part in &stopped {
        let risks: Vec<_> = part.risks.iter().map(|risk| name(risk.kind)).collect();
        eprintln!(
            "  {} {} ({})",
            part.change.tip.get(..9).unwrap_or(&part.change.tip),
            part.change.title,
            risks.join(", ")
        );
    }
    eprintln!("Tell Firda what it does and why it is risky, and wait. Do not look for another way to push.");
    Ok(ExitCode::FAILURE)
}

/// git writes a commit that does not exist as zeros.
fn is_none(commit: &str) -> bool {
    commit.bytes().all(|byte| byte == b'0')
}

fn name(kind: RiskKind) -> &'static str {
    match kind {
        RiskKind::Database => "changes the database",
        RiskKind::Security => "changes security",
        RiskKind::Api => "changes an interface",
        RiskKind::Configuration => "changes configuration",
        RiskKind::RemovedTests => "removes tests",
    }
}
