use std::path::PathBuf;

use anyhow::{Error, anyhow};
use serde::{Deserialize, Serialize};

use crate::app::{App, Menu, MenuItem, ModelResponse};
use crate::central_ui::ui::modeltable::model_table;
use crate::config::{Config, save_config};
use super::local_call::call_ollama;
use super::local_import::import_ollama;

pub(super) trait Model {
    fn new(name: &str, desc: &str, context: &str, arg_env: &str, arg: &str) -> Self;
    fn call(&self, message: &str) -> Result<ModelResponse, Error>;
    fn name(&self) -> &str;
    fn description(&self) -> &str;
    fn context(&self) -> &str;
    fn display(&self) -> String {
        model_table(self.name(), self.description(), self.context())
    }
}

#[derive(Deserialize, Serialize)]
pub struct LocalModel {
    name: String,
    description: String,
    context: String,
    port: String,
    command: String
}

impl Model for LocalModel {
    fn new(name: &str, desc: &str, context: &str, arg_env: &str, arg: &str) -> Self {
        LocalModel {
            name: String::from(name),
            description: String::from(desc),
            context: String::from(context),
            port: String::from(arg_env),
            command: String::from(arg)
        }
    }

    fn call(&self, message: &str) -> Result<ModelResponse, Error> {
        match self.command.strip_prefix("ollama run ") {
            Some(model) => call_ollama(&self.port, model.trim(), &self.context, message),
            None => Err(anyhow!("{} isn't an Ollama model, so it can't be called yet.", self.name)),
        }
    }

    fn name(&self) -> &str { &self.name }
    fn description(&self) -> &str { &self.description }
    fn context(&self) -> &str { &self.context }
}

#[derive(Deserialize, Serialize)]
pub struct SubscriptionModel {
    name: String,
    description: String,
    context: String,
    arg_env: String,
    command: String
}

impl Model for SubscriptionModel {
    fn new(name: &str, desc: &str, context: &str, arg_env: &str, arg: &str) -> Self {
        SubscriptionModel {
            name: String::from(name),
            description: String::from(desc),
            context: String::from(context),
            arg_env: String::from(arg_env),
            command: String::from(arg)
        }
    }

    fn call(&self, _message: &str) -> Result<ModelResponse, Error> {
        Err(anyhow!("Not implemented yet"))
    }

    fn name(&self) -> &str { &self.name }
    fn description(&self) -> &str { &self.description }
    fn context(&self) -> &str { &self.context }
}

#[derive(Deserialize, Serialize)]
pub struct ApiModel {
    name: String,
    description: String,
    context: String,
    api_key_env: String,
    url: String
}

impl Model for ApiModel {
    fn new(name: &str, desc: &str, context: &str, arg_env: &str, arg: &str) -> Self {
        ApiModel {
            name: String::from(name),
            description: String::from(desc),
            context: String::from(context),
            api_key_env: String::from(arg_env),
            url: String::from(arg)
        }
    }

    fn call(&self, _message: &str) -> Result<ModelResponse, Error> {
        Err(anyhow!("Not implemented yet"))
    }

    fn name(&self) -> &str { &self.name }
    fn description(&self) -> &str { &self.description }
    fn context(&self) -> &str { &self.context }
}

#[derive(Deserialize, Serialize)]
#[serde(tag = "type")]
pub enum AnyModel {
    Local(LocalModel),
    Subscription(SubscriptionModel),
    Api(ApiModel)
}

impl AnyModel {
    fn name(&self) -> &str {
        match self {
            AnyModel::Local(model) => model.name(),
            AnyModel::Subscription(model) => model.name(),
            AnyModel::Api(model) => model.name(),
        }
    }

    pub fn call(&self, message: &str) -> Result<ModelResponse, Error> {
        match self {
            AnyModel::Local(model) => model.call(message),
            AnyModel::Subscription(model) => model.call(message),
            AnyModel::Api(model) => model.call(message),
        }
    }

    fn display(&self) -> String {
        match self {
            AnyModel::Local(model) => model.display(),
            AnyModel::Subscription(model) => model.display(),
            AnyModel::Api(model) => model.display(),
        }
    }
}

fn models_dir() -> Result<PathBuf, String> {
    match dirs::config_dir() {
        Some(path) => Ok(path.join("Catbar").join("models")),
        None => Err(String::from("!!! No config directory found !!!")),
    }
}

fn model_path(name: &str) -> Result<PathBuf, String> {
    Ok(models_dir()?.join(format!("{name}.toml")))
}

/// Names of all saved models, taken from the filenames without opening the files.
pub(super) fn model_names() -> Result<Vec<String>, String> {
    let entries = match std::fs::read_dir(models_dir()?) {
        Ok(entries) => entries,
        // First run: nothing has been saved yet.
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(err) => return Err(format!("Failed to read the models folder: {err}")),
    };
    let mut names = Vec::new();
    for entry in entries {
        let path = match entry {
            Ok(entry) => entry.path(),
            Err(err) => return Err(format!("Failed to read the models folder: {err}")),
        };
        if path.extension().is_none_or(|ext| ext != "toml") { continue}
        if let Some(name) = path.file_stem().and_then(|stem| stem.to_str()) {
            names.push(String::from(name));
        }
    }
    names.sort();
    Ok(names)
}

fn load_model(name: &str) -> Result<AnyModel, String> {
    let contents = match std::fs::read_to_string(model_path(name)?) {
        Ok(contents) => contents,
        Err(err) => return Err(format!("Failed to read {name}.toml: {err}")),
    };
    let model: AnyModel = match toml::from_str(&contents) {
        Ok(model) => model,
        Err(err) => return Err(format!("{name}.toml is corrupted:\n{err}")),
    };
    // Models are found by filename, so the two have to agree.
    if model.name() != name {
        return Err(format!("{name}.toml has a different name inside: {}", model.name()))
    }
    Ok(model)
}

/// Saves a new model to its own file. Never overwrites an existing one.
pub(super) fn save_model(model: &AnyModel) -> Result<(), String> {
    let name = model.name();
    if !valid_name(name) {
        return Err(String::from("Model names can only use letters, numbers, spaces, dots, - and _"))
    }
    if name_taken(name, &model_names()?) {
        return Err(format!("A model named {name} already exists."))
    }
    let contents = match toml::to_string_pretty(model) {
        Ok(contents) => contents,
        Err(err) => return Err(format!("Failed to serialize {name}: {err}")),
    };
    if let Err(err) = std::fs::create_dir_all(models_dir()?) {
        return Err(format!("Failed to create the models folder: {err}"))
    }
    match std::fs::write(model_path(name)?, contents) {
        Ok(_) => Ok(()),
        Err(err) => Err(format!("Failed to save {name}: {err}")),
    }
}

fn valid_name(name: &str) -> bool {
    !name.is_empty()
        && name.trim() == name
        && name.chars().all(|ch| ch.is_alphanumeric() || " -_.".contains(ch))
}

/// Ignores capitals, because Windows treats such filenames as the same file.
pub(super) fn name_taken(name: &str, names: &[String]) -> bool {
    names.iter().any(|other| other.to_lowercase() == name.to_lowercase())
}

pub fn model(args: &str, app: &mut App) -> Result<String, String> {
    let (subcommand, params) = args.split_once(' ').unwrap_or((args, ""));
    match subcommand.trim() {
        "add" => { create()},
        "info" => { info(params, app)},
        "remove" => { remove(params, app)},
        "import" => { import(params, app)},
        "righthand" => { righthand(params, app)},
        _ => {
            app.menu = Some(Menu {
                title: String::from("Model manage: "),
                items: vec![
                    MenuItem::from("Add a new model to the list", "/model add"),
                    MenuItem::from("Import local models", "/model import"),
                    MenuItem::from("Choose your righthand model", "/model righthand"),
                    MenuItem::from("Show your list of models", "/model info"),
                    MenuItem::from("Remove a model from the list", "/model remove")
                ],
                selected: 0
            });
            Ok(String::from(""))
        }
    }
}

/// Opens a menu of all saved models that runs `/model <command> <name>`.
fn pick_model(title: &str, command: &str, names: &[String], app: &mut App) -> Result<String, String> {
    if names.is_empty() {
        return Err(String::from("No models in list."))
    }
    app.menu = Some(Menu {
        title: String::from(title),
        items: names.iter().map(|name| MenuItem::from(name, &format!("/model {command} {name}"))).collect(),
        selected: 0
    });
    Ok(String::from(""))
}

fn remove(args: &str, app: &mut App) -> Result<String, String> {
    let names = model_names()?;
    let name = args.trim();
    if names.iter().any(|other| other == name) {
        if let Err(err) = std::fs::remove_file(model_path(name)?) {
            return Err(format!("Failed to remove {name}: {err}"))
        }
        if app.righthand.as_deref() == Some(name) {
            app.righthand = None;
            save_config(&Config { righthand: None })?;
        }
        return Ok(format!("Succesfully removed {name} from your list."))
    }
    pick_model("Which model to remove?", "remove", &names, app)
}

fn create() -> Result<String, String> {
    let samples = vec![
        AnyModel::Local(LocalModel::new("Whiskers", "Plans the work and splits it into steps", "You plan the work and split it into steps.", "", "echo whiskers")),
        AnyModel::Local(LocalModel::new("Mittens", "Writes the code", "You write the code.", "", "echo mittens")),
        AnyModel::Local(LocalModel::new("Shadow", "Tests the code and reports bugs", "You test the code and report bugs.", "", "echo shadow"))
    ];
    let existing = model_names()?;
    for model in samples {
        if name_taken(model.name(), &existing) { continue}
        save_model(&model)?;
    }
    Ok(String::from("Karp"))
}

fn import(args: &str, app: &mut App) -> Result<String, String> {
    match args.trim() {
        "ollama" => { import_ollama()},
        _ => {
            app.menu = Some(Menu {
                title: String::from("Where to import models from?"),
                items: vec![
                    MenuItem::from("Ollama", "/model import ollama")
                ],
                selected: 0
            });
            Ok(String::from(""))
        }
    }
}

fn righthand(args: &str, app: &mut App) -> Result<String, String> {
    let names = model_names()?;
    let name = args.trim();
    if names.iter().any(|other| other == name) {
        // Reports a broken file now instead of at the first question.
        load_model(name)?;
        app.righthand = Some(String::from(name));
        save_config(&Config { righthand: app.righthand.clone() })?;
        return Ok(format!("{name} is now your righthand."))
    }
    pick_model("Which model should be your righthand?", "righthand", &names, app)
}

/// Loads a model and waits for its answer, so call this from a background thread.
pub fn ask_model(name: &str, message: &str) -> Result<ModelResponse, String> {
    load_model(name)?.call(message).map_err(|err| err.to_string())
}

fn info(args: &str, app: &mut App) -> Result<String, String> {
    let names = model_names()?;
    let name = args.trim();
    if names.iter().any(|other| other == name) {
        return Ok(load_model(name)?.display())
    }
    pick_model("Which model's info would you like to see?", "info", &names, app)
}
