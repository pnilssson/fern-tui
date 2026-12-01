mod common;

use common::{Result, repo, run, write};
use fern_git::{pull, summary};

fn commit(dir: &std::path::Path, name: &str) -> Result<()> {
    write(dir, name, "text\n")?;
    run(dir, &["add", "."])?;
    run(dir, &["commit", "-q", "-m", name])
}

#[test]
fn fast_forwards_a_clone_and_refuses_diverged_history() -> Result<()> {
    let origin = repo()?;
    let parent = tempfile::tempdir()?;
    let clone = parent.path().join("clone");
    run(
        parent.path(),
        &["clone", "-q", &origin.path().to_string_lossy(), "clone"],
    )?;

    commit(origin.path(), "first.txt")?;
    pull(&clone)?;

    assert!(clone.join("first.txt").exists());
    assert_eq!(summary(&clone)?.behind, 0);

    commit(origin.path(), "second.txt")?;
    commit(&clone, "local.txt")?;
    let error = pull(&clone).unwrap_err();

    let message = error.to_string();
    assert!(!message.starts_with("hint"), "{message}");
    assert!(message.contains("fast-forward"), "{message}");
    assert!(!clone.join("second.txt").exists());

    Ok(())
}
