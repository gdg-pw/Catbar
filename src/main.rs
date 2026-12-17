mod central_ui;
mod app;
mod functions;

use crossterm::event::{self, Event, KeyCode};

use crate::app::App;

fn main() -> std::io::Result<()> {
    crossterm::execute!(std::io::stdout(), crossterm::event::EnableMouseCapture)?;
    let mut app = App::new();
    central_ui::ui::inputdraw::setup_cursor()?;

    let result = ratatui::run(|terminal| {
        loop {
            let mut max_scroll = 0;
            terminal.draw(|frame| {
                max_scroll = central_ui::draw(frame, &app);
            })?;
            app.scroll = app.scroll.min(max_scroll);

            match event::read()? {
                Event::Key(key) => {
                    if key.code == KeyCode::Esc {break}
                    else {app.handle_key(key)}
                },
                Event::Mouse(mouse) => {
                    app.handle_mouse(mouse);
                }
                _ => {}
            }
        };

        Ok(())
    });

    central_ui::ui::inputdraw::restore_cursor()?;
    return result
}
