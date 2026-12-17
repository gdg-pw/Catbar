#[path = "ui/mod.rs"]
mod ui;

use ratatui::{
    Frame,
    layout::{Layout, Constraint, Direction},
    style::{Color, Style},
    widgets::{Block, Borders, BorderType, Paragraph},
};

use ratatui::style::Color::{Gray, White, Blue};

pub fn draw(frame: &mut Frame) {
    let layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Min(1),
            Constraint::Length(ui::inputdraw::INPUT_HEIGHT),
        ]).split(frame.area());
    
    let style = Style::default()
        .fg(Gray);

    let welcomeblock = Block::default()
        .borders(Borders::ALL)
        .title("History here");
    
    let welcomepar = Paragraph::new("History here")
        .block(welcomeblock);

    frame.render_widget(welcomepar, layout[0]);

    ui::inputdraw::draw_input(frame, layout[1]);
}