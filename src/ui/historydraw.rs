use ratatui::{
    Frame,
    layout::Rect,
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::Paragraph,
};

use super::modeltable::LABELS;
use super::theme::{BORDER, DIM, ERROR, OUTPUT, SEPARATOR, TEXT};
use crate::app::{Entry, ModelResponse};

const PAD_X: u16 = 1;
const PROMPT: &str = ">> ";
const INDENT: &str = "   ";
const ERROR_PROMPT: &str = "/!\\ ";
const ERROR_INDENT: &str = "    ";

/// Draws the history scrolled `scroll` lines up from the bottom.
/// Returns the largest scroll value that still makes sense (the top of the history).
pub fn draw_history(frame: &mut Frame, area: Rect, history: &[Entry], scroll: usize) -> usize {
    let area = Rect {
        x: area.x + PAD_X,
        width: area.width.saturating_sub(2 * PAD_X),
        ..area
    };
    let lead_width = [PROMPT, INDENT, ERROR_PROMPT, ERROR_INDENT]
        .iter()
        .map(|lead| lead.chars().count())
        .max()
        .unwrap_or(0);
    if area.width as usize <= lead_width || area.height == 0 {
        return 0;
    }
    let text_width = area.width as usize - lead_width;
    let indent = Span::styled(INDENT, Style::new().fg(DIM));

    // The main menu is the start of the history, so it scrolls away like a terminal's welcome text.
    let mut lines = super::banner::banner(area.width, area.height);
    if !history.is_empty() {
        lines.push(separator(area.width as usize));
    }
    for entry in history {
        match entry {
            Entry::Input(text) => {
                let first = Span::styled(PROMPT, Style::new().fg(BORDER).add_modifier(Modifier::BOLD));
                push_wrapped(&mut lines, text, text_width, first, indent.clone(), Style::new().fg(TEXT));
            }
            Entry::Output(text) => {
                let start = lines.len();
                push_wrapped(&mut lines, text, text_width, indent.clone(), indent.clone(), Style::new().fg(OUTPUT));
                lines[start..].iter_mut().for_each(color_borders);
                lines[start..].iter_mut().for_each(color_label);
                lines.push(Line::default());
            }
            Entry::Response(model, response) => {
                push_wrapped(&mut lines, model, text_width, indent.clone(), indent.clone(), Style::new().fg(DIM));
                push_wrapped(&mut lines, &response.message, text_width, indent.clone(), indent.clone(), Style::new().fg(TEXT));
                push_wrapped(&mut lines, &response_stats(response), text_width, indent.clone(), indent.clone(), Style::new().fg(DIM));
                lines.push(Line::default());
            }
            Entry::Error(text) => {
                let first = Span::styled(ERROR_PROMPT, Style::new().fg(ERROR).add_modifier(Modifier::BOLD));
                let rest = Span::raw(ERROR_INDENT);
                push_wrapped(&mut lines, text, text_width, first, rest, Style::new().fg(ERROR));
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

/// The line under a response, like "2.4s · 312 in · 87 out".
fn response_stats(response: &ModelResponse) -> String {
    let mut stats = format!("{:.1}s", response.elapsed.as_secs_f64());
    if let Some(tokens) = &response.tokens {
        stats.push_str(&format!(" · {} in · {} out", tokens.input, tokens.output));
    }
    stats
}

/// Line between the banner and the messages.
fn separator(width: usize) -> Line<'static> {
    Line::styled("─".repeat(width), Style::new().fg(SEPARATOR))
}

/// Recolors box-drawing characters, so tables get the same border color as the input box.
fn color_borders(line: &mut Line<'static>) {
    let is_border = |ch: char| ('\u{2500}'..='\u{257F}').contains(&ch);
    let mut spans: Vec<Span<'static>> = Vec::new();
    for span in line.spans.drain(..) {
        let border_style = span.style.fg(BORDER);
        let mut last = None;
        for ch in span.content.chars() {
            let border = is_border(ch);
            if last == Some(border) {
                if let Some(current) = spans.last_mut() {
                    current.content.to_mut().push(ch);
                }
            } else {
                let style = if border { border_style } else { span.style };
                spans.push(Span::styled(ch.to_string(), style));
                last = Some(border);
            }
        }
    }
    line.spans = spans;
}

/// Colors a model table's section label. Expects a line already split by `color_borders`.
fn color_label(line: &mut Line<'static>) {
    let [_, border, cell, ..] = line.spans.as_mut_slice() else { return };
    // The text under a label is indented further, so it never matches.
    let label = cell.content.strip_prefix(' ').unwrap_or("").trim_end();
    if border.content == "│" && LABELS.contains(&label) {
        cell.style = cell.style.fg(SEPARATOR);
    }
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
