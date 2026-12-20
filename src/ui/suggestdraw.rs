use ratatui::{
    Frame,
    layout::Rect,
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Clear},
};

use crate::functions::COMMANDS;
use super::inputdraw::{draw_help, draw_outer_edge};
use super::theme::{BORDER, DIM, PANEL_BG, SELECTED_BG, TEXT};

const MAX_ROWS: usize = 6;
const MARKER: &str = "» ";
const GAP: usize = 3;
const HELP: &str = "Tab to complete · ↑↓ to choose · Enter to send";

/// Autocomplete list above the input box. Names line up with the typed text.
pub fn draw_suggestions(
    frame: &mut Frame,
    history: Rect,
    input_area: Rect,
    typed: &str,
    suggestions: &[usize],
    selected: usize,
) {
    let items: Vec<(&str, &str)> = suggestions.iter().filter_map(|&i| COMMANDS.get(i).copied()).collect();
    if items.is_empty() {
        return;
    }
    draw_help(frame, input_area, HELP);

    let marker_width = MARKER.chars().count();
    let name_width = items.iter().map(|(name, _)| name.chars().count()).max().unwrap_or(0);
    let desc_width = items.iter().map(|(_, desc)| desc.chars().count()).max().unwrap_or(0);

    // Edges + marker + name + gap + description + right pad.
    let width = (2 + marker_width + name_width + GAP + desc_width + 1) as u16;
    let rows = items.len().min(MAX_ROWS);
    let height = rows as u16 + 2;

    let x = history.x + 1;
    let width = width.min(history.right().saturating_sub(x));
    if width < 8 || height > history.height {
        return;
    }

    let area = Rect { x, y: history.bottom() - height, width, height };
    frame.render_widget(Clear, area);
    frame.render_widget(Block::new().style(Style::new().bg(PANEL_BG)), area);
    draw_outer_edge(frame.buffer_mut(), area, BORDER);

    let selected = selected.min(items.len() - 1);
    let first = (selected + 1).saturating_sub(rows);

    for (row, (i, (name, desc))) in items.iter().enumerate().skip(first).take(rows).enumerate() {
        let y = area.y + 1 + row as u16;
        let is_selected = i == selected;
        if is_selected {
            let bar = Rect { x: area.x + 1, y, width: area.width - 2, height: 1 };
            frame.render_widget(Block::new().style(Style::new().bg(SELECTED_BG)), bar);
        }

        let mut spans = vec![if is_selected {
            Span::styled(MARKER, Style::new().fg(BORDER).add_modifier(Modifier::BOLD))
        } else {
            Span::raw(" ".repeat(marker_width))
        }];
        spans.extend(highlighted_name(name, typed, is_selected));
        let pad = name_width - name.chars().count() + GAP;
        spans.push(Span::raw(" ".repeat(pad)));
        spans.push(Span::styled(*desc, Style::new().fg(DIM)));

        let line_area = Rect { x: area.x + 1, y, width: area.width - 2, height: 1 };
        frame.render_widget(Line::from(spans), line_area);
    }
}

/// The name with the letters matched by `typed` in the border colour.
fn highlighted_name<'a>(name: &'a str, typed: &str, selected: bool) -> Vec<Span<'a>> {
    let base = if selected {
        Style::new().fg(TEXT).add_modifier(Modifier::BOLD)
    } else {
        Style::new().fg(TEXT)
    };
    let hit = Style::new().fg(BORDER).add_modifier(Modifier::BOLD);

    let mut wanted = typed.chars().peekable();
    name.char_indices()
        .map(|(i, ch)| {
            let end = i + ch.len_utf8();
            if wanted.peek() == Some(&ch) {
                wanted.next();
                Span::styled(&name[i..end], hit)
            } else {
                Span::styled(&name[i..end], base)
            }
        })
        .collect()
}
