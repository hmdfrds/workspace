//! Repositories and worktrees below one root folder (R10).

mod support;
use std::path::Path;
use support::TestRepo;
use workspace_git::discover;

#[test]
fn a_worktree_belongs_to_its_repository() {
    let repo = TestRepo::new();
    repo.write("a.txt", "x\n");
    repo.commit("Start");
    repo.git(&["worktree", "add", "-q", "-b", "helper", "../shop-helper"]);
    std::fs::create_dir_all(repo.root().join("notes/deep")).unwrap();
    std::fs::create_dir_all(repo.root().join("broken/.git")).unwrap();

    let repos = discover::repos(repo.root()).unwrap();
    assert_eq!(
        repos.iter().map(|r| r.name.as_str()).collect::<Vec<_>>(),
        ["shop"],
        "the worktree and the broken folder are no repositories"
    );

    let trees = discover::worktrees(repos[0].path.as_ref()).unwrap();
    assert_eq!(trees.iter().map(|t| t.branch.as_deref()).collect::<Vec<_>>(), [Some("main"), Some("helper")]);

    std::fs::write(Path::new(&trees[1].path).join("new file.txt"), "y").unwrap();
    std::fs::write(Path::new(&trees[1].path).join("a.txt"), "changed").unwrap();
    assert_eq!(discover::uncommitted(trees[1].path.as_ref()).unwrap(), 2);
    assert_eq!(discover::uncommitted(trees[0].path.as_ref()).unwrap(), 0);
}

#[test]
fn a_removed_worktree_folder_is_marked_missing() {
    let repo = TestRepo::new();
    repo.commit("Start");
    repo.git(&["worktree", "add", "-q", "--detach", "../gone"]);
    std::fs::remove_dir_all(repo.root().join("gone")).unwrap();
    let trees = discover::worktrees(&repo.path).unwrap();
    assert_eq!((trees[1].missing, trees[1].branch.as_deref()), (true, None));
}
