//! Merged changes, unfinished work, files and patches (R10).

mod support;
use support::{TestRepo, titled};
use workspace_api::repos::{FileStatus, Stage};
use workspace_git::{detail, habits, history};

#[test]
fn a_merged_branch_is_one_change_with_its_files() {
    let repo = TestRepo::new();
    repo.write("old name.txt", "one\ntwo\nthree\nfour\nfive\n");
    repo.write("gone.txt", "bye\n");
    repo.commit("Start");
    repo.git(&["checkout", "-q", "-b", "feature/SHOP-142-login"]);
    repo.git(&["mv", "old name.txt", "new name.txt"]);
    repo.commit("First step");
    repo.git(&["rm", "-q", "gone.txt"]);
    repo.write("src/login.ts", "a\nb\n");
    repo.commit("Second step");
    repo.git(&["checkout", "-q", "main"]);
    repo.git(&[
        "merge",
        "-q",
        "--no-ff",
        "-m",
        "Merged in feature/SHOP-142-login (pull request #12)\n\nFix the login",
        "feature/SHOP-142-login",
    ]);

    let changes = history::merged(&repo.path, "main", 10).unwrap();
    assert_eq!(changes.iter().map(|c| c.title.as_str()).collect::<Vec<_>>(), ["Fix the login", "Start"]);
    let change = &changes[0];
    assert_eq!(
        (change.number, change.keys.as_slice(), change.stage),
        (Some(12), &["SHOP-142".to_owned()][..], Stage::Merged)
    );

    assert_eq!(change.head.as_deref(), Some(repo.git(&["rev-parse", "feature/SHOP-142-login"]).as_str()));
    let shared = history::shared(&repo.path, &[]).unwrap();
    assert_eq!(history::get(&repo.path, &shared, &change.id[..9]).unwrap().as_ref(), Some(change));

    let files = detail::files(&repo.path, change).unwrap();
    let seen: Vec<_> =
        files.iter().map(|f| (f.path.as_str(), f.status.clone(), f.lines.map(|l| (l.added, l.removed)))).collect();
    assert_eq!(
        seen,
        [
            ("gone.txt", FileStatus::Deleted, Some((0, 1))),
            ("new name.txt", FileStatus::Renamed { from: "old name.txt".to_owned() }, Some((0, 0))),
            ("src/login.ts", FileStatus::Added, Some((2, 0))),
        ]
    );
    let patch = detail::patch(&repo.path, change, &files[2]).unwrap();
    assert!(patch.contains("+a\n+b\n") && !patch.contains("gone.txt"), "{patch}");
    // The first commit has nothing before it and must still show its files.
    assert_eq!(detail::files(&repo.path, &changes[1]).unwrap().len(), 2);
}

#[test]
fn a_request_merged_off_the_first_parent_is_found() {
    let repo = TestRepo::new();
    repo.commit("Start");
    repo.git(&["checkout", "-q", "-b", "fix"]);
    repo.write("fix.txt", "x\n");
    repo.commit("Fix it");
    repo.git(&["checkout", "-q", "main"]);
    repo.git(&["merge", "-q", "--no-ff", "-m", "Merge pull request #5 from someone/fix\n\nThe fix", "fix"]);
    // Someone brings their own branch up to date and then moves main to it.
    repo.git(&["checkout", "-q", "-b", "other", "main~1"]);
    repo.commit("Other work");
    repo.git(&["merge", "-q", "--no-ff", "-m", "Merge branch 'main' into other", "main"]);
    repo.git(&["checkout", "-q", "main"]);
    repo.git(&["merge", "-q", "--ff-only", "other"]);
    let first_parent = repo.git(&["log", "--first-parent", "--format=%s", "main"]);
    assert!(!first_parent.contains("#5"), "the test must build the case it is about");
    let changes = history::merged(&repo.path, "main", 10).unwrap();
    assert_eq!(titled(&changes, "The fix").number, Some(5));
}

#[test]
fn unfinished_work_leaves_out_releases_and_merged_branches() {
    let repo = TestRepo::new();
    repo.commit("Start");
    for (branch, title) in [("release-9", "Release only"), ("work", "Half done"), ("merged", "Done")] {
        repo.git(&["checkout", "-q", "-b", branch, "main"]);
        repo.write(&format!("{branch}.txt"), "x\n");
        repo.commit(title);
    }
    repo.git(&["checkout", "-q", "main"]);
    repo.git(&["merge", "-q", "--no-ff", "-m", "Merge branch 'merged'", "merged"]);
    let shared = history::shared(&repo.path, &["release-9".to_owned(), "no such release".to_owned()]).unwrap();
    assert_eq!(shared.iter().map(|branch| branch.name.as_str()).collect::<Vec<_>>(), ["main", "release-9"]);
    let open = history::open(&repo.path, &shared, 10).unwrap();
    assert_eq!(
        open.iter().map(|c| (c.title.as_str(), c.branch.as_deref(), c.stage)).collect::<Vec<_>>(),
        [("Half done", Some("work"), Stage::Open)]
    );
    assert_eq!(detail::files(&repo.path, &open[0]).unwrap()[0].path, "work.txt");
    assert_eq!(history::get(&repo.path, &shared, &open[0].id).unwrap().as_ref(), Some(&open[0]));
    for wrong in ["", "--all", "0123456789", "no such commit"] {
        assert_eq!(history::get(&repo.path, &shared, wrong).unwrap(), None, "{wrong:?}");
    }
}

/// Firda brings one fix to several releases, so most branches are not cut from main.
#[test]
fn a_port_to_a_release_shows_only_itself() {
    let repo = TestRepo::new();
    repo.commit("Start");
    repo.git(&["checkout", "-q", "-b", "release-9"]);
    repo.write("only here.sql", "x\n");
    let release = repo.commit("Release only");
    repo.git(&["checkout", "-q", "-b", "port"]);
    repo.write("fix.txt", "x\n");
    repo.commit("Port the fix");
    let shared = || history::shared(&repo.path, &["release-9".to_owned()]).unwrap();
    let open = history::open(&repo.path, &shared(), 10).unwrap();
    assert_eq!((open.len(), open[0].base.as_str()), (1, release.as_str()));
    let files = detail::files(&repo.path, &open[0]).unwrap();
    assert_eq!(files.iter().map(|file| file.path.as_str()).collect::<Vec<_>>(), ["fix.txt"]);

    // On the release it is finished, and still the same change to whoever has its commit.
    repo.git(&["checkout", "-q", "release-9"]);
    repo.git(&["merge", "-q", "--ff-only", "port"]);
    assert_eq!(history::open(&repo.path, &shared(), 10).unwrap(), []);
    let change = history::get(&repo.path, &shared(), &open[0].id).unwrap().unwrap();
    assert_eq!((change.stage, change.base.as_str()), (Stage::Merged, release.as_str()));
}

#[test]
fn main_is_found_by_its_usual_names() {
    let repo = TestRepo::new();
    assert_eq!(history::main_branch(&repo.path).unwrap(), None, "a repository without commits has no branch yet");
    repo.commit("Start");
    assert_eq!(history::main_branch(&repo.path).unwrap().as_deref(), Some("main"));
}

#[test]
fn a_file_that_usually_changes_too_is_missed() {
    let repo = TestRepo::new();
    for step in 0..6 {
        repo.write("menu.ts", &format!("{step}\n"));
        repo.write("menu.spec.ts", &format!("{step}\n"));
        repo.write("removed later.ts", &format!("{step}\n"));
        repo.write(&format!("other {step}.ts"), "x\n");
        repo.commit("Both");
    }
    repo.git(&["rm", "-q", "removed later.ts"]);
    repo.commit("Remove it");
    let commits = habits::commits(&repo.path, "main").unwrap();
    let missed = habits::missed(&repo.path, "main", &commits, &["menu.ts".to_owned()]).unwrap();
    let seen: Vec<_> = missed.iter().map(|m| (m.path.as_str(), m.with.as_str(), m.together, m.times)).collect();
    assert_eq!(seen, [("menu.spec.ts", "menu.ts", 6, 6)]);
    let both = ["menu.ts".to_owned(), "menu.spec.ts".to_owned()];
    assert_eq!(habits::missed(&repo.path, "main", &commits, &both).unwrap(), []);
}
