use ratatui::{
    Frame,
    layout::Rect,
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Clear},
};

use crate::app::Menu;
use super::inputdraw::{draw_help, draw_outer_edge};
use super::theme::{BORDER, OUTPUT, PANEL_BG, SELECTED_BG, TEXT};

const MIN_WIDTH: u16 = 28;
const PAD_X: u16 = 2;
const MARKER: &str = "» ";
const HELP: &str = "↑↓ to choose · Enter to select · Esc to close";

/// Popup on the bottom of `history`, just above the input box. Also swaps the key help.
pub fn draw_menu(frame: &mut Frame, history: Rect, input: Rect, menu: &Menu) {
    draw_help(frame, input, HELP);
    if menu.items.is_empty() {
        return;
    }

    let marker_width = MARKER.chars().count();
    let text_width = menu
        .items
        .iter()
        .map(|item| Line::from(item.label.as_str()).width() + marker_width)
        .chain(std::iter::once(Line::from(menu.title.as_str()).width()))
        .max()
        .unwrap_or(0) as u16;

    // Edges + title + items.
    let width = (text_width + 2 * PAD_X + 2).max(MIN_WIDTH).min(history.width);
    let height = (menu.items.len() as u16 + 3).min(history.height);
    if width < 2 * PAD_X + 4 || height < 4 {
        return;
    }

    let area = Rect { x: history.x, y: history.bottom() - height, width, height };
    frame.render_widget(Clear, area);
    frame.render_widget(Block::new().style(Style::new().bg(PANEL_BG)), area);
    draw_outer_edge(frame.buffer_mut(), area, BORDER);

    let inner = Rect { x: area.x + PAD_X, width: area.width - 2 * PAD_X, height: 1, ..area };
    let title = Line::styled(menu.title.as_str(), Style::new().fg(BORDER).add_modifier(Modifier::BOLD));
    frame.render_widget(title, Rect { y: area.y + 1, ..inner });

    // Scroll the list so the selected item stays visible when the popup is cut short.
    let rows = (height - 3) as usize;
    let selected = menu.selected.min(menu.items.len() - 1);
    let first = (selected + 1).saturating_sub(rows);

    for (row, (i, item)) in menu.items.iter().enumerate().skip(first).take(rows).enumerate() {
        let y = area.y + 2 + row as u16;
        let line = if i == selected {
            let bar = Rect { x: area.x + 1, y, width: area.width - 2, height: 1 };
            frame.render_widget(Block::new().style(Style::new().bg(SELECTED_BG)), bar);
            Line::from(vec![
                Span::styled(MARKER, Style::new().fg(BORDER).add_modifier(Modifier::BOLD)),
                Span::styled(item.label.as_str(), Style::new().fg(TEXT).add_modifier(Modifier::BOLD)),
            ])
        } else {
            Line::from(vec![
                Span::raw(" ".repeat(marker_width)),
                Span::styled(item.label.as_str(), Style::new().fg(OUTPUT)),
            ])
        };
        frame.render_widget(line, Rect { y, ..inner });
    }
}
