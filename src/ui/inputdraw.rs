use ratatui::{
    Frame,
    buffer::Buffer,
    layout::Rect,
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Clear},
};

use super::theme::{BORDER, BORDER_RGB, DIM, PANEL_BG, TEXT};

// Empty (black) space around the box.
const MARGIN_TOP: u16 = 1;
const MARGIN_BOTTOM: u16 = 1;
const MARGIN_X: u16 = 0;

// Box rows: border + text + border.
const BOX_HEIGHT: u16 = 3;

pub const INPUT_HEIGHT: u16 = MARGIN_TOP + BOX_HEIGHT + MARGIN_BOTTOM;

const HELP: &str = "Enter send · PgUp/PgDn scroll · Ctrl+Q quit";
const PLACEHOLDER: &str = "Ask your head model, or type / for commands";

pub fn draw_input(frame: &mut Frame, area: Rect, input: &str, cursor: usize, show_cursor: bool) {
    let box_area = Rect {
        x: area.x + MARGIN_X,
        y: area.y + MARGIN_TOP,
        width: area.width.saturating_sub(2 * MARGIN_X),
        height: area.height.saturating_sub(MARGIN_TOP + MARGIN_BOTTOM),
    };
    if box_area.width < 6 || box_area.height < 3 {
        return;
    }
    draw_help(frame, area, HELP);

    frame.render_widget(Block::new().style(Style::new().fg(TEXT).bg(PANEL_BG)), box_area);
    draw_outer_edge(frame.buffer_mut(), box_area, BORDER);

    let text_area = Rect {
        x: box_area.x + 2,
        y: box_area.y + (box_area.height - 1) / 2,
        width: box_area.width - 4,
        height: 1,
    };

    const PROMPT: &str = "> ";
    let avail = (text_area.width as usize).saturating_sub(PROMPT.len());
    let (visible, cursor_cols) = visible_window(input, cursor, avail);

    let content = if input.is_empty() {
        Span::styled(PLACEHOLDER, Style::new().fg(DIM))
    } else {
        Span::styled(visible, Style::new().fg(TEXT))
    };
    let line = Line::from(vec![
        Span::styled(PROMPT, Style::new().fg(BORDER).add_modifier(Modifier::BOLD)),
        content,
    ]);
    frame.render_widget(line, text_area);

    if show_cursor {
        let cursor_x = text_area.x + (PROMPT.len() + cursor_cols) as u16;
        frame.set_cursor_position((cursor_x, text_area.y));
    }
}

/// Key help, centred in the empty row under the input box.
pub(super) fn draw_help(frame: &mut Frame, area: Rect, text: &str) {
    if MARGIN_BOTTOM == 0 || area.height == 0 {
        return;
    }
    let help_area = Rect { y: area.bottom() - 1, height: 1, ..area };
    frame.render_widget(Clear, help_area);
    frame.render_widget(Line::styled(text, Style::new().fg(DIM)).centered(), help_area);
}

/// "↓ N more" in the empty row under the input box, shown while the history is scrolled up.
pub fn draw_scroll_hint(frame: &mut Frame, area: Rect, lines_below: usize) {
    if lines_below == 0 || MARGIN_BOTTOM == 0 {
        return;
    }
    let hint = format!("↓ {lines_below} more ");
    let width = hint.chars().count() as u16;
    if width + MARGIN_X >= area.width {
        return;
    }
    let hint_area = Rect {
        x: area.right() - MARGIN_X - width,
        y: area.bottom() - 1,
        width,
        height: 1,
    };
    frame.render_widget(Line::styled(hint, Style::new().fg(BORDER).add_modifier(Modifier::BOLD)), hint_area);
}

/// Blinking bar cursor in the border colour. Call once before the main loop.
pub fn setup_cursor() -> std::io::Result<()> {
    let (r, g, b) = BORDER_RGB;
    crossterm::execute!(
        std::io::stdout(),
        crossterm::cursor::SetCursorStyle::BlinkingBar,
        crossterm::style::Print(format!("\x1b]12;rgb:{r:02x}/{g:02x}/{b:02x}\x07")),
    )
}

/// Puts the terminal's own cursor shape and colour back. Call once on exit.
pub fn restore_cursor() -> std::io::Result<()> {
    crossterm::execute!(
        std::io::stdout(),
        crossterm::cursor::SetCursorStyle::DefaultUserShape,
        crossterm::style::Print("\x1b]112\x07"),
    )
}

/// The part of `text` that fits in `width` columns while keeping the cursor in view,
/// plus how many columns into that part the cursor sits.
fn visible_window(text: &str, cursor: usize, width: usize) -> (&str, usize) {
    let chars: Vec<(usize, usize)> = text
        .char_indices()
        .map(|(i, ch)| (i, Span::raw(ch.to_string()).width()))
        .collect();
    let cursor = cursor.min(chars.len());
    let before_cursor = width.saturating_sub(1); // keep one column free for the cursor

    let mut start = cursor;
    let mut cursor_cols = 0;
    while start > 0 && cursor_cols + chars[start - 1].1 <= before_cursor {
        start -= 1;
        cursor_cols += chars[start].1;
    }

    let mut end = start;
    let mut used = 0;
    while end < chars.len() && used + chars[end].1 <= width {
        used += chars[end].1;
        end += 1;
    }

    let byte = |i: usize| chars.get(i).map_or(text.len(), |c| c.0);
    (&text[byte(start)..byte(end)], cursor_cols)
}

/// Thin border along the outermost edge of `area`; the cell backgrounds stay as they are.
pub(super) fn draw_outer_edge(buf: &mut Buffer, area: Rect, color: Color) {
    let (left, right) = (area.left(), area.right() - 1);
    let (top, bottom) = (area.top(), area.bottom() - 1);

    for y in top..=bottom {
        for x in left..=right {
            let symbol = match (x == left, x == right, y == top, y == bottom) {
                (true, _, true, _) => "🭽",
                (_, true, true, _) => "🭾",
                (true, _, _, true) => "🭼",
                (_, true, _, true) => "🭿",
                (_, _, true, _) => "▔",
                (_, _, _, true) => "▁",
                (true, _, _, _) => "▏",
                (_, true, _, _) => "▕",
                _ => continue,
            };
            buf[(x, y)].set_symbol(symbol).set_fg(color);
        }
    }
}
