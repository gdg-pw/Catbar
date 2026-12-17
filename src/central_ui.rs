#[path = "ui/mod.rs"]
pub mod ui;

use ratatui::{
    Frame,
    layout::{Layout, Constraint, Direction},
    widgets::{Block, Borders, Paragraph},
};

use crate::app::App;

pub fn draw(frame: &mut Frame, app: &App) {
    let layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Min(1),
            Constraint::Length(ui::inputdraw::INPUT_HEIGHT),
        ]).split(frame.area());

    let welcomeblock = Block::default()
        .borders(Borders::ALL)
        .title("History here");
    
    let welcomepar = Paragraph::new("History here")
        .block(welcomeblock);

    frame.render_widget(welcomepar, layout[0]);

    ui::inputdraw::draw_input(frame, layout[1], &app.input, app.cursor);
}