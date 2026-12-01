mod common;

use std::path::PathBuf;

use common::{Result, repo, run};
use fern_git::worktrees;

#[test]
fn lists_the_main_checkout_and_linked_worktrees() -> Result<()> {
    let dir = repo()?;
    let other = tempfile::tempdir()?;
    let linked = other.path().join("feature");
    let detached = other.path().join("detached");
    run(
        dir.path(),
        &[
            "worktree",
            "add",
            "-q",
            "-b",
            "feature",
            &linked.to_string_lossy(),
        ],
    )?;
    run(
        dir.path(),
        &[
            "worktree",
            "add",
            "-q",
            "--detach",
            &detached.to_string_lossy(),
        ],
    )?;

    let found: Vec<(PathBuf, String)> = worktrees(dir.path())?
        .into_iter()
        .map(|tree| Ok((tree.path.canonicalize()?, tree.branch)))
        .collect::<Result<_>>()?;

    assert_eq!(found.len(), 3);
    assert!(found.contains(&(dir.path().canonicalize()?, "main".to_owned())));
    assert!(found.contains(&(linked.canonicalize()?, "feature".to_owned())));
    let short = found
        .iter()
        .find(|(path, _)| *path == detached.canonicalize().unwrap_or_default());
    assert_eq!(short.map(|(_, branch)| branch.len()), Some(7));

    Ok(())
}
