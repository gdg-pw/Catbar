use ratatui::{
    Frame,
    layout::Rect,
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::Paragraph,
};

use super::theme::{BORDER, DIM, OUTPUT, TEXT};
use crate::app::Entry;

const PAD_X: u16 = 1;
const PROMPT: &str = ">> ";
const INDENT: &str = "./  ";

/// Placeholder main menu. It is drawn as the first lines of the history,
/// so it scrolls away with it like a terminal's welcome message.
fn banner(width: u16) -> Vec<Line<'static>> {
    let orange = Style::new().fg(BORDER);
    let title = Style::new().fg(TEXT).add_modifier(Modifier::BOLD);
    let dim = Style::new().fg(DIM);

    vec![
        Line::default(),
        Line::from(vec![Span::styled("  /\\_/\\    ", orange), Span::styled("CATBAR", title)]),
        Line::from(vec![
            Span::styled(" ( o.o )   ", orange),
            Span::styled(concat!("v", env!("CARGO_PKG_VERSION"), " · main menu placeholder"), dim),
        ]),
        Line::from(vec![
            Span::styled("  > ^ <    ", orange),
            Span::styled("type and press Enter · Esc to quit", dim),
        ]),
        Line::default(),
        Line::styled("─".repeat(width as usize), dim),
        Line::default(),
    ]
}

/// Draws the history scrolled `scroll` lines up from the bottom.
/// Returns the largest scroll value that still makes sense (the top of the history).
pub fn draw_history(frame: &mut Frame, area: Rect, history: &[Entry], scroll: usize) -> usize {
    let area = Rect {
        x: area.x + PAD_X,
        width: area.width.saturating_sub(2 * PAD_X),
        ..area
    };
    let lead_width = PROMPT.chars().count().max(INDENT.chars().count());
    if area.width as usize <= lead_width || area.height == 0 {
        return 0;
    }
    let text_width = area.width as usize - lead_width;
    let indent = Span::styled(INDENT, Style::new().fg(DIM));

    let mut lines = banner(area.width);
    for entry in history {
        match entry {
            Entry::Input(text) => {
                let first = Span::styled(PROMPT, Style::new().fg(BORDER).add_modifier(Modifier::BOLD));
                push_wrapped(&mut lines, text, text_width, first, indent.clone(), Style::new().fg(TEXT));
            }
            Entry::Output(text) => {
                push_wrapped(&mut lines, text, text_width, indent.clone(), indent.clone(), Style::new().fg(OUTPUT));
                lines.push(Line::default());
            }
        }
    }

    let height = area.height as usize;
    let max_scroll = lines.len().saturating_sub(height);
    let scroll = scroll.min(max_scroll);

    let skip = max_scroll - scroll;
    let visible: Vec<Line> = lines.into_iter().skip(skip).take(height).collect();
    frame.render_widget(Paragraph::new(visible), area);

    max_scroll
}

/// Splits `text` into rows of at most `width` columns (and at '\n'), adding them to `lines`.
/// The first row starts with `first`, every following row with `rest`.
fn push_wrapped(
    lines: &mut Vec<Line<'static>>,
    text: &str,
    width: usize,
    first: Span<'static>,
    rest: Span<'static>,
    style: Style,
) {
    let mut prefix = Some(first);
    for source_line in text.split('\n') {
        let mut row = String::new();
        let mut used = 0;
        let mut rows = Vec::new();
        for ch in source_line.chars() {
            let w = Span::raw(ch.to_string()).width();
            if used + w > width {
                rows.push(std::mem::take(&mut row));
                used = 0;
            }
            row.push(ch);
            used += w;
        }
        rows.push(row);

        for row in rows {
            let lead = prefix.take().unwrap_or_else(|| rest.clone());
            lines.push(Line::from(vec![lead, Span::styled(row, style)]));
        }
    }
}
