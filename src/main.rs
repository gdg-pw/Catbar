mod central_ui;
mod app;
mod config;
mod functions;

use std::time::Duration;

use crossterm::event::{self, Event};

use crate::app::App;

fn main() -> std::io::Result<()> {
    crossterm::execute!(std::io::stdout(), crossterm::event::EnableMouseCapture)?;
    let mut app = App::new();
    central_ui::ui::inputdraw::setup_cursor()?;

    let result = ratatui::run(|terminal| {
        loop {
            if app.quit {break;}
            app.check_answer();

            let mut max_scroll = 0;

            terminal.draw(|frame| {
                max_scroll = central_ui::draw(frame, &app);
            })?;
            app.scroll = app.scroll.min(max_scroll);
            app.maxscroll = max_scroll;

            // While a model is answering, wake up regularly to check on it.
            if app.pending.is_some() && !event::poll(Duration::from_millis(100))? { continue}

            match event::read()? {
                Event::Key(key) => {
                    app.handle_key(key);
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
