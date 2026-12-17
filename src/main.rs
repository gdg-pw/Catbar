mod central_ui;
mod app;

use crossterm::event::{self, Event, KeyCode};

use crate::app::App;

fn main() -> std::io::Result<()> {
    let mut app = App::new();
    central_ui::ui::inputdraw::setup_cursor()?;

    let result = ratatui::run(|terminal| {
        loop {
            terminal.draw(|frame| {
            central_ui::draw(frame, &app);
            })?;

            match event::read()? {
                Event::Key(key) => {
                    if key.code == KeyCode::Esc {break}
                    else {app.handle_key(key)}
                },
                _ => {}
            }
        };

        Ok(())
    });

    central_ui::ui::inputdraw::restore_cursor()?;
    return result
}
