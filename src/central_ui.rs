#[path = "ui/mod.rs"]
pub mod ui;

use ratatui::{
    Frame,
    layout::{Layout, Constraint, Direction},
};

use crate::app::App;

/// Draws the whole screen. Returns the largest useful scroll value for the history.
pub fn draw(frame: &mut Frame, app: &App) -> usize {
    let layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Min(1),
            Constraint::Length(ui::inputdraw::INPUT_HEIGHT),
        ]).split(frame.area());

    let max_scroll = ui::historydraw::draw_history(frame, layout[0], &app.history, app.scroll);

    ui::inputdraw::draw_input(frame, layout[1], &app.input, app.cursor);
    ui::inputdraw::draw_scroll_hint(frame, layout[1], app.scroll.min(max_scroll));

    max_scroll
}