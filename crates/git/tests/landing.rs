//! Where did it land, on a repository with the ways a fix really travels (D9, R11).

mod support;
use support::{TestRepo, titled};
use workspace_api::repos::Landing;
use workspace_git::{history, landing::landing};

const BEFORE: &str =
    "import cookie from 'cookie';\n\nexport function save(token) {\n  cookie.set('token', token);\n}\n";
const AFTER: &str = "import cookie from 'cookie';\n\nexport function save(token) {\n  const options = { secure: true, sameSite: 'strict' };\n  cookie.set('token', token, options);\n}\n";

#[test]
fn finds_a_fix_however_it_was_ported() {
    let repo = TestRepo::new();
    repo.write("login.ts", BEFORE);
    repo.commit("Start");
    for branch in ["release-picked", "release-rewritten", "release-without", "release-half"] {
        repo.git(&["branch", branch]);
    }
    repo.write("login.ts", AFTER);
    let fix = repo.commit("Send the login cookie only over https");

    repo.git(&["checkout", "-q", "release-picked"]);
    repo.git(&["cherry-pick", &fix]);

    // By hand, in two commits, with other spaces, in a file that has changed since: no commit or patch is the same.
    repo.git(&["checkout", "-q", "release-rewritten"]);
    repo.write("login.ts", &format!("// release notes\n{BEFORE}"));
    repo.commit("Add a note");
    repo.write("login.ts", &format!("// release notes\n{}", AFTER.replace("  const", "    const")));
    repo.commit("Backport cookie thing");

    repo.git(&["checkout", "-q", "release-half"]);
    repo.write("login.ts", &BEFORE.replace("\n}", "\n  const options = { secure: true, sameSite: 'strict' };\n}"));
    repo.commit("Backport, but the options are never used");

    let changes = history::merged(&repo.path, "main", 10).unwrap();
    let change = titled(&changes, "Send the login cookie only over https");
    let branches =
        ["release-picked", "release-rewritten", "release-without", "release-half", "main"].map(str::to_owned);
    let shares = landing(&repo.path, change, &branches).unwrap();
    let verdicts: Vec<_> = shares.iter().map(|share| share.landing()).collect();
    assert_eq!(
        verdicts,
        [Landing::Landed, Landing::Landed, Landing::NotThere, Landing::Check, Landing::Landed],
        "{shares:?}"
    );
}

#[test]
fn a_branch_that_does_not_exist_has_nothing() {
    let repo = TestRepo::new();
    repo.write("a.txt", "the first line of text\n");
    repo.commit("Start");
    let changes = history::merged(&repo.path, "main", 10).unwrap();
    let shares = landing(&repo.path, &changes[0], &["no-such-branch".to_owned()]).unwrap();
    assert_eq!(shares[0].landing(), Landing::NotThere);
}

#[test]
fn a_picture_says_nothing() {
    let repo = TestRepo::new();
    repo.commit("Start");
    std::fs::write(repo.path.join("logo.png"), b"\x89PNG\0\0\0\nsome bytes here\n").unwrap();
    repo.commit("Add the logo");
    let changes = history::merged(&repo.path, "main", 10).unwrap();
    let shares = landing(&repo.path, titled(&changes, "Add the logo"), &["main".to_owned()]).unwrap();
    assert_eq!(shares[0].landing(), Landing::Unknown);
}
