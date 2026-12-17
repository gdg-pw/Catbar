use ratatui::{
    Frame,
    buffer::Buffer,
    layout::Rect,
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::Block,
};

const PANEL_BG: Color = Color::Rgb(54, 55, 60);
const TEXT: Color = Color::Rgb(225, 226, 232);
const BORDER: Color = Color::Rgb(170, 85, 40);
const ACCENT: Color = Color::Rgb(190, 192, 204);

// Empty (black) space around the box.
const MARGIN_TOP: u16 = 1;
const MARGIN_BOTTOM: u16 = 1;
const MARGIN_X: u16 = 0;

// Box rows: border + text + border.
const BOX_HEIGHT: u16 = 3;

pub const INPUT_HEIGHT: u16 = MARGIN_TOP + BOX_HEIGHT + MARGIN_BOTTOM;

pub fn draw_input(frame: &mut Frame, area: Rect) {
    let box_area = Rect {
        x: area.x + MARGIN_X,
        y: area.y + MARGIN_TOP,
        width: area.width.saturating_sub(2 * MARGIN_X),
        height: area.height.saturating_sub(MARGIN_TOP + MARGIN_BOTTOM),
    };
    if box_area.width < 6 || box_area.height < 3 {
        return;
    }

    frame.render_widget(Block::new().style(Style::new().fg(TEXT).bg(PANEL_BG)), box_area);
    draw_outer_edge(frame.buffer_mut(), box_area, BORDER);

    let text_area = Rect {
        x: box_area.x + 2,
        y: box_area.y + (box_area.height - 1) / 2,
        width: box_area.width - 4,
        height: 1,
    };

    let prompt = Line::from(vec![Span::styled(
        "> ",
        Style::new().fg(ACCENT).add_modifier(Modifier::BOLD),
    )]);
    frame.render_widget(prompt, text_area);

    frame.set_cursor_position((text_area.x + 2, text_area.y));
}

/// Thin border along the outermost edge of `area`; the cell backgrounds stay as they are.
fn draw_outer_edge(buf: &mut Buffer, area: Rect, color: Color) {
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
