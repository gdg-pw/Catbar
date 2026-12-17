mod central_ui;

use crossterm::event::{self, Event, KeyCode};
use crossterm::terminal::{
    enable_raw_mode,
    disable_raw_mode,
};

fn main() -> std::io::Result<()> {
    enable_raw_mode()?;

    let result = ratatui::run(|mut terminal| {
        loop {
            terminal.draw(|frame| {
            central_ui::draw(frame);
            })?;

            match event::read()? {
                Event::Key(key) => {
                    if key.code == KeyCode::Esc {break}
                }
                _ => {}
            }
        };

        Ok(())
    });

    disable_raw_mode()?;
    return result
}
