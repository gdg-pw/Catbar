use crate::app::{App, Menu, MenuItem};

pub fn help(args: &str, app: &mut App) -> Result<String, String> {
    let (subcommand, params) = args.split_once(' ').unwrap_or((args, ""));
    match subcommand.trim() {
        "base" => { help_base()},
        "model" => { help_model(params, app)},
        _ => {
            app.menu = Some(Menu {
                title: String::from("What to help with?"),
                items: vec![
                    MenuItem::from("Base commands", "/help base"),
                    MenuItem::from("Model related", "/help model")
                ],
                selected: 0
            });
            Ok(String::from(""))
        }
    }
}

fn help_base() -> Result<String, String> {
    Ok(String::from("/setup - gives a setup guide \n/clear - clears the terminal"))
}

fn help_model(args: &str, app: &mut App) -> Result<String, String> {
    match args.trim() {
        "add" => { Ok(String::from("/model add - adds a new model to your list"))},
        "import" => { Ok(String::from("/model import ollama - adds the models installed in Ollama to your list \nWithout a source it lets you pick one"))},
        "righthand" => { Ok(String::from("/model righthand <name> - sets the model that answers when you type \nWithout a name it lets you pick one from your list"))},
        "info" => { Ok(String::from("/model info <name> - shows info about a model \nWithout a name it lets you pick one from your list"))},
        "remove" => { Ok(String::from("/model remove <name> - removes a model from your list \nWithout a name it lets you pick one from your list"))},
        _ => {
            app.menu = Some(Menu {
                title: String::from("Which model command?"),
                items: vec![
                    MenuItem::from("Add a model", "/help model add"),
                    MenuItem::from("Import local models", "/help model import"),
                    MenuItem::from("Choose your righthand", "/help model righthand"),
                    MenuItem::from("Show model info", "/help model info"),
                    MenuItem::from("Remove a model", "/help model remove")
                ],
                selected: 0
            });
            Ok(String::from(""))
        }
    }
}

pub fn setup(args: &str) -> Result<String, String> {
    Ok(format!("What are you even setting up? {}", args))
}

pub fn clear(app: &mut App) -> Result<String, String> {
    app.history = Vec::new();
    app.scroll = 0;
    Ok(String::from(""))
}