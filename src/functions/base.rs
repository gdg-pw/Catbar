use crate::app::{App, Menu, MenuItem};

pub fn help(args: &str, app: &mut App) -> String {
    let (subcommand, _) = args.split_once(' ').unwrap_or((args, ""));
    match subcommand.trim() {
        "base" => { help_base()},
        "model" => { help_model()},
        _ => {
            app.menu = Some(Menu {
                title: String::from("What to help with?"),
                items: vec![
                    MenuItem::from("Base commands", "/help base"),
                    MenuItem::from("Model related", "/help model")
                ],
                selected: 0
            });
            String::from("")
        }
    }
}

fn help_base() -> String {
    String::from("/setup - gives a setup guide \n/clear - clears the terminal")
}

fn help_model() -> String {
    String::from("No model funcs yet...")
}

pub fn setup(args: &str) -> String {
    String::from(format!("What are you even setting up? {}", args))
}

pub fn clear(app: &mut App) -> String {
    app.history = Vec::new();
    app.scroll = 0;
    String::from("")
}