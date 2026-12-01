use std::path::{Path, PathBuf};

use crate::Error;
use crate::run::git;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Worktree {
    pub path: PathBuf,
    pub branch: String,
}

pub fn worktrees(dir: &Path) -> Result<Vec<Worktree>, Error> {
    let output = git(dir, &["worktree", "list", "--porcelain"])?;

    Ok(parse(&String::from_utf8_lossy(&output)))
}

fn parse(text: &str) -> Vec<Worktree> {
    text.split("\n\n").filter_map(entry).collect()
}

fn entry(block: &str) -> Option<Worktree> {
    let mut path = None;
    let mut head = "";
    let mut branch = None;
    for line in block.lines() {
        if let Some(value) = line.strip_prefix("worktree ") {
            path = Some(PathBuf::from(value));
        } else if let Some(value) = line.strip_prefix("HEAD ") {
            head = value;
        } else if let Some(value) = line.strip_prefix("branch ") {
            branch = Some(value.strip_prefix("refs/heads/").unwrap_or(value));
        } else if line == "bare" || line.starts_with("prunable") {
            return None;
        }
    }

    Some(Worktree {
        path: path?,
        branch: branch.map_or_else(|| head.chars().take(7).collect(), str::to_owned),
    })
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::parse;

    #[test]
    fn lists_branches_and_short_hashes_and_skips_bare_and_stale_entries() {
        let text = "\
worktree /repos/app
HEAD 1111111111111111111111111111111111111111
branch refs/heads/main

worktree /repos/app-fix
HEAD 2222222222222222222222222222222222222222
branch refs/heads/fix/login
locked testing

worktree /repos/app-detached
HEAD 3333333333333333333333333333333333333333
detached

worktree /repos/app-gone
HEAD 4444444444444444444444444444444444444444
branch refs/heads/gone
prunable gitdir file points to non-existent location

worktree /repos/app.git
bare

";
        let found: Vec<_> = parse(text)
            .into_iter()
            .map(|tree| (tree.path, tree.branch))
            .collect();

        assert_eq!(
            found,
            [
                (PathBuf::from("/repos/app"), "main".to_owned()),
                (PathBuf::from("/repos/app-fix"), "fix/login".to_owned()),
                (PathBuf::from("/repos/app-detached"), "3333333".to_owned()),
            ]
        );
    }
}
