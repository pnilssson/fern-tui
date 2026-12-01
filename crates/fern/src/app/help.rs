use super::{Focus, Mode};

type Binding = (&'static str, &'static str);

const FILES: [Binding; 15] = [
    ("↑ ↓  j k", "Move"),
    ("→ l ⏎", "Open folder or read file"),
    ("← h ⌫", "Go up a folder"),
    ("g G", "Top / bottom"),
    ("J K", "Scroll the preview"),
    ("f", "Filter this folder"),
    ("d", "Full file / diff"),
    (".", "Show hidden files"),
    ("R", "Refresh"),
    ("w", "Switch worktree"),
    ("u U", "Pull this repo / all behind"),
    ("tab 1 2", "Switch Files / Changes"),
    ("drag", "Select text, copy on release"),
    ("c", "Copy path menu"),
    ("q", "Quit"),
];

const CHANGES: [Binding; 15] = [
    ("↑ ↓  j k", "Move"),
    ("→ l", "Read the change"),
    ("⏎", "Reveal in Files"),
    ("n N", "Next / previous change"),
    ("g G", "Top / bottom"),
    ("J K", "Scroll the preview"),
    ("f", "Filter the changes"),
    ("d", "Full file / diff"),
    ("R", "Refresh"),
    ("w", "Switch worktree"),
    ("u U", "Pull this repo / all behind"),
    ("tab 1 2", "Switch Files / Changes"),
    ("drag", "Select text, copy on release"),
    ("c", "Copy path menu"),
    ("q", "Quit"),
];

const PREVIEW: [Binding; 9] = [
    ("↑ ↓  j k", "Scroll"),
    ("g G", "Top / bottom"),
    ("n N", "Next / previous change"),
    ("f", "Search, ⏎ ↓ next, ↑ previous"),
    ("d", "Full file / diff"),
    ("← h esc", "Back to the list"),
    ("drag", "Select text, copy on release"),
    ("c", "Copy path menu"),
    ("q", "Quit"),
];

const REPOS: [Binding; 4] = [
    ("*", "Changed files"),
    ("?", "Untracked files"),
    ("↑", "Commits ahead of upstream"),
    ("↓", "Commits behind upstream"),
];

pub(super) fn legend(mode: Mode, focus: Focus) -> &'static [Binding] {
    match (focus, mode) {
        (Focus::List, Mode::Files) => &REPOS,
        _ => &[],
    }
}

pub(super) fn bindings(mode: Mode, focus: Focus) -> &'static [Binding] {
    match (focus, mode) {
        (Focus::Preview, _) => &PREVIEW,
        (Focus::List, Mode::Files) => &FILES,
        (Focus::List, Mode::Changes) => &CHANGES,
    }
}
