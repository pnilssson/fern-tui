use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::thread;

use fern_git::Summary;
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::widgets::ListState;

use super::filter::{delete_word, rank};
use super::{App, Focus};
use crate::Msg;
use crate::ui::files::shown;

#[derive(Clone)]
pub struct Tree {
    pub path: PathBuf,
    pub branch: String,
    pub place: String,
    pub current: bool,
    label: String,
}

impl Tree {
    pub fn label(&self) -> &str {
        &self.label
    }
}

pub struct Picker {
    pub query: String,
    pub state: ListState,
    pub summaries: HashMap<PathBuf, Summary>,
    all: Vec<Tree>,
    pub found: Vec<(Tree, Vec<u32>)>,
}

impl Picker {
    fn new(all: Vec<Tree>) -> Self {
        let found = all.iter().map(|tree| (tree.clone(), Vec::new())).collect();
        let mut state = ListState::default();
        if !all.is_empty() {
            state.select(Some(0));
        }

        Self {
            query: String::new(),
            state,
            summaries: HashMap::new(),
            all,
            found,
        }
    }
}

impl App {
    pub(super) fn open_picker(&mut self) {
        if !self.in_repo {
            self.say("Not a git repository".to_owned());

            return;
        }

        let trees = match fern_git::worktrees(&self.root) {
            Ok(trees) => trees,
            Err(error) => {
                self.say(error.to_string());

                return;
            }
        };
        let home = std::env::var_os("HOME");
        let mut all: Vec<Tree> = trees
            .into_iter()
            .map(|tree| {
                let place = shown(&tree.path, home.as_deref().map(Path::new));

                Tree {
                    label: format!("{} {place}", tree.branch),
                    current: tree.path == self.root,
                    branch: tree.branch,
                    path: tree.path,
                    place,
                }
            })
            .collect();
        all.sort_by_key(|tree| !tree.current);

        for tree in &all {
            let path = tree.path.clone();
            let messages = self.messages.clone();
            thread::spawn(move || {
                if let Ok(summary) = fern_git::summary(&path) {
                    let _ = messages.send(Msg::Worktree(path, summary));
                }
            });
        }
        self.picker = Some(Picker::new(all));
    }

    pub(super) fn apply_worktree(&mut self, path: PathBuf, summary: Summary) {
        if let Some(picker) = &mut self.picker {
            picker.summaries.insert(path, summary);
        }
    }

    pub(super) fn picker_key(&mut self, key: KeyEvent) {
        let Some(picker) = &mut self.picker else {
            return;
        };
        let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);
        match key.code {
            KeyCode::Esc => self.picker = None,
            KeyCode::Enter => {
                let path = picker
                    .state
                    .selected()
                    .and_then(|index| picker.found.get(index))
                    .map(|(tree, _)| tree.path.clone());
                self.picker = None;
                if let Some(path) = path {
                    self.go(path);
                }
            }
            KeyCode::Up => picker.state.select_previous(),
            KeyCode::Down => picker.state.select_next(),
            KeyCode::Char('p' | 'k') if ctrl => picker.state.select_previous(),
            KeyCode::Char('n' | 'j') if ctrl => picker.state.select_next(),
            KeyCode::Char('u') if ctrl => self.refine(String::clear),
            KeyCode::Char('w') if ctrl => self.refine(delete_word),
            KeyCode::Backspace => self.refine(|query| {
                query.pop();
            }),
            KeyCode::Char(ch) if !ctrl => self.refine(|query| query.push(ch)),
            _ => {}
        }
    }

    fn refine(&mut self, change: impl FnOnce(&mut String)) {
        let Some(picker) = &mut self.picker else {
            return;
        };

        change(&mut picker.query);
        picker.found = if picker.query.is_empty() {
            picker
                .all
                .iter()
                .map(|tree| (tree.clone(), Vec::new()))
                .collect()
        } else {
            rank(
                &mut self.matcher,
                &picker.all,
                |tree| tree.label(),
                &picker.query,
            )
        };
        picker.state.select(if picker.found.is_empty() {
            None
        } else {
            Some(0)
        });
    }

    fn go(&mut self, path: PathBuf) {
        if path == self.root {
            return;
        }

        let inside = self.cwd.strip_prefix(&self.root).unwrap_or(Path::new(""));
        let same = path.join(inside);
        let target = if same.is_dir() { same } else { path };
        let name = self.selected_entry().map(|entry| entry.name.clone());

        self.focus = Focus::List;
        let cwd = self.relocate(target);
        self.settle(cwd);
        self.load_dir(name.as_deref());
    }
}

#[cfg(test)]
mod tests {
    use std::path::{Path, PathBuf};
    use std::process::Command;
    use std::sync::mpsc;

    use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

    use super::super::{App, Mode};

    fn git(dir: &Path, args: &[&str]) {
        let status = Command::new("git")
            .current_dir(dir)
            .args([
                "-c",
                "user.name=tester",
                "-c",
                "user.email=tester@example.com",
                "-c",
                "commit.gpgsign=false",
            ])
            .args(args)
            .status()
            .unwrap();
        assert!(status.success());
    }

    fn plain(path: PathBuf) -> PathBuf {
        match path.to_str().and_then(|text| text.strip_prefix(r"\\?\")) {
            Some(rest) => PathBuf::from(rest),
            None => path,
        }
    }

    fn press(app: &mut App, code: KeyCode) {
        app.key(KeyEvent::new(code, KeyModifiers::NONE));
    }

    fn pick(app: &mut App, query: &str) {
        press(app, KeyCode::Char('w'));
        for ch in query.chars() {
            press(app, KeyCode::Char(ch));
        }
        press(app, KeyCode::Enter);
    }

    #[test]
    fn switching_keeps_the_folder_and_handles_worktrees_inside_the_repo() {
        let dir = tempfile::tempdir().unwrap();
        let base = plain(dir.path().canonicalize().unwrap());
        let main = base.join("repo");
        std::fs::create_dir_all(main.join("src")).unwrap();
        git(&main, &["init", "-q", "-b", "main"]);
        std::fs::write(main.join("src/lib.rs"), "").unwrap();
        git(&main, &["add", "."]);
        git(&main, &["commit", "-q", "-m", "init"]);
        let sibling = base.join("zebra");
        let nested = main.join(".worktrees/yak");
        git(
            &main,
            &[
                "worktree",
                "add",
                "-q",
                "-b",
                "zebra",
                sibling.to_str().unwrap(),
            ],
        );
        git(
            &main,
            &[
                "worktree",
                "add",
                "-q",
                "-b",
                "yak",
                nested.to_str().unwrap(),
            ],
        );

        let (requests, _worker) = mpsc::channel();
        let (messages, _inbox) = mpsc::channel();
        let mut app = App::new(main.clone(), main.join("src"), true, requests, messages);
        app.mode = Mode::Changes;

        press(&mut app, KeyCode::Char('w'));
        assert_eq!(app.picker.as_ref().unwrap().found.len(), 3);
        press(&mut app, KeyCode::Esc);

        pick(&mut app, "zebra");
        assert_eq!(app.root, sibling);
        assert_eq!(app.cwd, sibling.join("src"));
        assert!(app.mode == Mode::Changes);

        press(&mut app, KeyCode::Char('w'));
        let picker = app.picker.as_ref().unwrap();
        assert!(picker.found[0].0.current);
        assert_eq!(picker.state.selected(), Some(0));
        press(&mut app, KeyCode::Esc);

        pick(&mut app, "yak");
        assert_eq!(app.root, nested);
        assert_eq!(app.cwd, nested.join("src"));

        pick(&mut app, "main");
        assert_eq!(app.root, main);
        assert_eq!(app.cwd, main.join("src"));
    }

    #[test]
    fn a_plain_folder_has_no_worktrees() {
        let dir = tempfile::tempdir().unwrap();
        let base = dir.path().canonicalize().unwrap();
        let (requests, _worker) = mpsc::channel();
        let (messages, _inbox) = mpsc::channel();
        let mut app = App::new(base.clone(), base, false, requests, messages);

        press(&mut app, KeyCode::Char('w'));

        assert!(app.picker.is_none());
        assert_eq!(app.notice(), Some("Not a git repository"));
    }
}
