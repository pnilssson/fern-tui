use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;

use fern_git::Summary;

use super::App;
use crate::Msg;

const WORKERS: usize = 8;

#[derive(Default)]
pub struct Pulls {
    pub pending: usize,
    pulled: usize,
    failed: Vec<(String, String)>,
}

fn name(path: &Path) -> String {
    path.file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default()
}

impl App {
    pub(super) fn pull(&mut self, all: bool) {
        if self.pulls.pending > 0 {
            self.say("Already updating".to_owned());

            return;
        }

        let targets = self.pull_targets(all);
        if targets.is_empty() {
            return;
        }

        self.pulls = Pulls {
            pending: targets.len(),
            ..Pulls::default()
        };
        let messages = self.messages.clone();
        thread::spawn(move || {
            let next = AtomicUsize::new(0);
            thread::scope(|scope| {
                for _ in 0..WORKERS.min(targets.len()) {
                    scope.spawn(|| {
                        while let Some(path) = targets.get(next.fetch_add(1, Ordering::Relaxed)) {
                            let result = fern_git::pull(path)
                                .and_then(|()| fern_git::summary(path))
                                .map_err(|error| error.to_string());
                            let _ = messages.send(Msg::Pulled(path.clone(), result));
                        }
                    });
                }
            });
        });
    }

    fn pull_targets(&mut self, all: bool) -> Vec<PathBuf> {
        if self.in_repo {
            return vec![self.root.clone()];
        }

        if all {
            let mut behind: Vec<PathBuf> = self
                .repos
                .iter()
                .filter(|(_, summary)| summary.behind > 0)
                .map(|(name, _)| self.cwd.join(name))
                .collect();
            behind.sort();
            if behind.is_empty() {
                self.say("No repos are behind".to_owned());
            }

            return behind;
        }

        let repo = self
            .selected_entry()
            .filter(|entry| self.repos.contains_key(&entry.name))
            .map(|entry| self.cwd.join(&entry.name));
        if repo.is_none() {
            self.say("Select a repository to update".to_owned());
        }

        repo.into_iter().collect()
    }

    pub(super) fn apply_pulled(&mut self, path: &Path, result: Result<Summary, String>) {
        self.pulls.pending = self.pulls.pending.saturating_sub(1);
        match result {
            Ok(summary) => {
                self.pulls.pulled += 1;
                if self.in_repo && path == self.root.as_path() {
                    self.refresh_all();
                } else if !self.in_repo && path.parent() == Some(self.cwd.as_path()) {
                    self.repos.insert(name(path), summary);
                }
            }
            Err(error) => self.pulls.failed.push((name(path), error)),
        }

        if self.pulls.pending == 0 {
            self.report_pulls();
        }
    }

    fn report_pulls(&mut self) {
        let Pulls { pulled, failed, .. } = std::mem::take(&mut self.pulls);
        match (pulled, failed.as_slice()) {
            (0, [(name, error)]) => self.fail(format!("{name}: {error}")),
            (_, []) => self.say(format!("Pulled {pulled}")),
            _ => {
                let names: Vec<&str> = failed.iter().map(|(name, _)| name.as_str()).collect();
                self.fail(format!(
                    "Pulled {pulled}, failed {}: {}",
                    failed.len(),
                    names.join(", ")
                ));
            }
        }
    }
}
