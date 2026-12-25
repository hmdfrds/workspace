//! What the AI did, in words a reader understands without knowing the tools (R9).
//!
//! Proof: the tests below.

use workspace_api::chat::{Step, StepState};

/// `Read src/login.ts`, `Reading src/login.ts`, `Could not read: File not found`.
pub fn words(step: &Step) -> String {
    let [doing, done, base] = match step.tool.strip_prefix("workspace_") {
        Some(call) => ours(call),
        None => theirs(&step.tool),
    }
    .unwrap_or(["Using a tool:", "Used a tool:", "use a tool"]);
    let about = if step.about.is_empty() { &step.tool } else { &step.about };
    match step.state {
        StepState::Running if doing.ends_with('.') => doing.trim_end_matches('.').to_owned(),
        StepState::Done if done.ends_with('.') => done.trim_end_matches('.').to_owned(),
        StepState::Running => format!("{doing} {about}"),
        StepState::Done => format!("{done} {about}"),
        // The text of a failed step is the reason.
        StepState::Failed => format!("Could not {base}: {about}"),
    }
}

/// The workspace's own tools, by the names of the calls in `workspace_api`. A full stop means that nothing follows.
fn ours(call: &str) -> Option<[&'static str; 3]> {
    Some(match call {
        "create" => ["Creating", "Created", "create it"],
        "update" | "replace" => ["Updating", "Updated", "update it"],
        "restore" => ["Bringing back", "Brought back", "bring it back"],
        "get" | "history" | "version" => ["Opening", "Opened", "open it"],
        "list" => ["Listing", "Listed", "list them"],
        "search" => ["Searching for", "Searched for", "search"],
        "today" => ["Opening today's note.", "Opened today's note.", "open today's note"],
        "activity" => ["Reading what happened lately.", "Read what happened lately.", "read what happened lately"],
        "repos" => ["Looking at the repositories.", "Looked at the repositories.", "look at the repositories"],
        "changes" => ["Looking at the last changes.", "Looked at the last changes.", "look at the last changes"],
        "change" => ["Reading a change.", "Read a change.", "read the change"],
        "patch" => ["Reading the changed lines of", "Read the changed lines of", "read the changed lines"],
        "get_picture" => ["Looking at a picture.", "Looked at a picture.", "look at the picture"],
        _ => return None,
    })
}

/// opencode's own tools, by their names in 2.6.4 (`packages/core/src/tool/plugin`).
fn theirs(tool: &str) -> Option<[&'static str; 3]> {
    Some(match tool {
        "read" => ["Reading", "Read", "read it"],
        "edit" | "write" | "patch" => ["Changing", "Changed", "change it"],
        "shell" => ["Running", "Ran", "run it"],
        "grep" | "glob" => ["Looking for", "Looked for", "look for it"],
        "webfetch" => ["Opening", "Opened", "open it"],
        "websearch" => ["Searching the web for", "Searched the web for", "search the web"],
        "subagent" => ["Handing out", "Handed out", "hand it out"],
        "wait" => ["Waiting for a helper.", "Waited for a helper.", "wait for a helper"],
        "todowrite" => ["Noting the next steps.", "Noted the next steps.", "note the next steps"],
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn step(tool: &str, about: &str, state: StepState) -> Step {
        Step { id: String::new(), tool: tool.to_owned(), about: about.to_owned(), state }
    }

    #[test]
    fn a_step_reads_as_a_sentence() {
        assert_eq!(words(&step("workspace_create", "Login times out", StepState::Done)), "Created Login times out");
        assert_eq!(words(&step("read", "File not found", StepState::Failed)), "Could not read it: File not found");
        assert_eq!(words(&step("workspace_changes", "", StepState::Running)), "Looking at the last changes");
        assert_eq!(words(&step("lsp", "hover", StepState::Done)), "Used a tool: hover");
    }

    #[test]
    fn reading_a_diff_and_changing_files_are_told_apart() {
        assert_eq!(words(&step("workspace_patch", "a.ts", StepState::Done)), "Read the changed lines of a.ts");
        assert_eq!(words(&step("patch", "a.ts", StepState::Done)), "Changed a.ts");
    }

    /// The names come from the source of `workspace_api`, because a list kept here would not know a new call.
    #[test]
    #[expect(clippy::disallowed_methods, reason = "the test reads our own source, not a repository")]
    fn every_call_an_ai_can_make_has_words() {
        let mut names = Vec::new();
        for file in std::fs::read_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/../api/src")).unwrap() {
            let source = std::fs::read_to_string(file.unwrap().path()).unwrap();
            for call in source.split("const NAME: &'static str = \"").skip(1) {
                let (name, rest) = call.split_once('"').unwrap();
                let (_, access) = rest.split_once("const ACCESS: Access = Access::").unwrap();
                if access.starts_with("Everyone") {
                    names.push(name.to_owned());
                }
            }
        }
        // The way of reading is right when it finds the one and leaves out the other.
        assert!(names.iter().any(|name| name == "get_picture"), "{names:?}");
        assert!(!names.iter().any(|name| name == "add_picture"), "{names:?}");
        for name in names {
            assert!(ours(&name).is_some(), "{name}");
        }
    }
}
