use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::{Color, Style};
use ratatui::text::Span;
use ratatui::widgets::Clear;

use super::dim;
use super::files::{counts, name_spans, query};
use super::list::{self, aligned, clip_start, width};
use super::{pane, title};
use crate::app::{Picker, Tree};

const WIDTH: u16 = 80;
const ROWS: u16 = 12;

pub fn draw(frame: &mut Frame, body: Rect, picker: &mut Picker) {
    let box_width = WIDTH.min(body.width);
    let height = (u16::try_from(picker.found.len()).unwrap_or(ROWS).max(1) + 2).min(ROWS + 2);
    let area = Rect {
        x: body.x + (body.width - box_width) / 2,
        y: body.y + body.height.saturating_sub(height) / 3,
        width: box_width,
        height: height.min(body.height),
    };
    let room = list::room(area);
    let rows = picker
        .found
        .iter()
        .map(|(tree, hits)| row(picker, tree, hits, room))
        .collect();
    let block = pane(title("Worktrees", area.width), true).title_bottom(query(&picker.query));

    frame.render_widget(Clear, area);
    list::draw(frame, area, block, rows, &mut picker.state, true);
}

fn row(picker: &Picker, tree: &Tree, hits: &[u32], room: usize) -> Vec<Span<'static>> {
    let mut right = Vec::new();
    if tree.current {
        right.push(Span::styled("current", dim()));
    }
    if let Some(summary) = picker.summaries.get(&tree.path) {
        right.extend(counts(summary));
    }

    let split = tree.branch.chars().count();
    let split_at = u32::try_from(split + 1).unwrap_or(u32::MAX);
    let branch_hits: Vec<u32> = hits.iter().copied().filter(|hit| *hit < split_at).collect();
    let place_hits: Vec<u32> = hits
        .iter()
        .filter_map(|hit| hit.checked_sub(split_at))
        .collect();

    let free = room.saturating_sub(split + 2 + width(&right) + 1);
    let place = clip_start(&tree.place, free);
    let place_hits = if place == tree.place {
        place_hits
    } else {
        Vec::new()
    };

    let mut left = name_spans(&tree.branch, &branch_hits, Style::new().fg(Color::Cyan));
    left.push(Span::raw("  "));
    left.extend(name_spans(&place, &place_hits, dim()));

    aligned(left, right, room)
}
