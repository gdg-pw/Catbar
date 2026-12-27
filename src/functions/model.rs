use std::path::{Path, PathBuf};

use anyhow::Error;
use serde::{Deserialize, Serialize};

use crate::app::{App, Menu, MenuItem};

#[derive(Deserialize, Serialize)]
enum Job {
    Planner,
    Implementer,
    Tester,
    All
}

#[derive(Deserialize, Serialize)]
enum Team {
    Main,
    Team(u8)
}

trait Model {
    fn new(name: &str, desc: &str, task: Job, team: Team, arg_env: &str, arg: &str) -> Self;
    fn call(message: &str) -> Result<String, Error>;
    fn name(&self) -> &str;
    fn description(&self) -> &str;
    fn task(&self) -> &Job;
    fn team(&self) -> &Team;
    fn display(&self) -> String {
        let job = match self.task() {
            Job::Planner => "Planner",
            Job::Implementer => "Implementer",
            Job::Tester => "Tester",
            Job::All => "Universal",
        };
        let team = match self.team() {
            Team::Main => String::from("Main"),
            Team::Team(number) => format!("Team {number}"),
        };
        format!(
            "{}\n  {}\n\n  Job   {job}\n  Team  {team}",
            self.name(), self.description()
        )
    }
}

#[derive(Deserialize, Serialize)]
pub struct LocalModel {
    name: String,
    description: String,
    task: Job,
    team: Team,
    arg_env: String,
    command: String
}

impl Model for LocalModel {
    fn new(name: &str, desc: &str, task: Job, team: Team, arg_env: &str, arg: &str) -> Self {
        LocalModel {
            name: String::from(name),
            description: String::from(desc),
            task: task,
            team: team,
            arg_env: String::from(arg_env),
            command: String::from(arg)
        }
    }

    fn call(message: &str) -> Result<String, Error> {
        Ok(String::from("Not implemented yet"))
    }

    fn name(&self) -> &str { &self.name }
    fn description(&self) -> &str { &self.description }
    fn task(&self) -> &Job { &self.task }
    fn team(&self) -> &Team { &self.team }
}

#[derive(Deserialize, Serialize)]
pub struct SubscriptionModel {
    name: String,
    description: String,
    task: Job,
    team: Team,
    arg_env: String,
    command: String
}

impl Model for SubscriptionModel {
    fn new(name: &str, desc: &str, task: Job, team: Team, arg_env: &str, arg: &str) -> Self {
        SubscriptionModel {
            name: String::from(name),
            description: String::from(desc),
            task: task,
            team: team,
            arg_env: String::from(arg_env),
            command: String::from(arg)
        }
    }

    fn call(message: &str) -> Result<String, Error> {
        Ok(String::from("Not implemented yet"))
    }

    fn name(&self) -> &str { &self.name }
    fn description(&self) -> &str { &self.description }
    fn task(&self) -> &Job { &self.task }
    fn team(&self) -> &Team { &self.team }
}

#[derive(Deserialize, Serialize)]
pub struct ApiModel {
    name: String,
    description: String,
    task: Job,
    team: Team,
    api_key_env: String
}

impl Model for ApiModel {
    fn new(name: &str, desc: &str, task: Job, team: Team, _arg_env: &str, arg: &str) -> Self {
        ApiModel {
            name: String::from(name),
            description: String::from(desc),
            task: task,
            team: team,
            api_key_env: String::from(arg)
        }
    }

    fn call(message: &str) -> Result<String, Error> {
        Ok(String::from("Not implemented yet"))
    }

    fn name(&self) -> &str { &self.name }
    fn description(&self) -> &str { &self.description }
    fn task(&self) -> &Job { &self.task }
    fn team(&self) -> &Team { &self.team }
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

    fn display(&self) -> String {
        match self {
            AnyModel::Local(model) => model.display(),
            AnyModel::Subscription(model) => model.display(),
            AnyModel::Api(model) => model.display(),
        }
    }
}

#[derive(Deserialize, Serialize)]
pub struct ModelList {
    pub models: Vec<AnyModel>
}

impl ModelList {
    fn save(&self) -> String {
        let contents = match toml::to_string_pretty(self) {
            Ok(val) => {val},
            Err(_) => { return String::from("Failed to serialize models.")},
        };
        let path = match models_path() {
            Some(path) => { path},
            None => { return String::from("!!! No config directory found !!!")},
        };
        match std::fs::create_dir_all(path.parent().expect("crah")) {
            Ok(_) => {},
            Err(_) => {return String::from("Failed to create directory.")},
        };
        match std::fs::write(path, contents) {
            Ok(_) => {String::from("Models saved succesfully.")},
            Err(_) => {String::from("Failed to save the models.")},
        }
    }

    pub fn load() -> Result<ModelList, String> {
        let path = match models_path() {
            Some(path) => { path},
            None => { return Err(String::from("!!! No config directory found !!!"))},
        };
        let contents = match std::fs::read_to_string(&path) {
            Ok(ctx) => { ctx},
            // First run: nothing has been saved yet.
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => {
                return Ok(ModelList { models: Vec::new() })
            },
            Err(err) => { return Err(format!("Failed to read the models file: {err}\n{}", back_up(&path)))},
        };
        match toml::from_str(&contents) {
            Ok(val) => { Ok(val)},
            Err(err) => { Err(format!("!!! Models file corrupted !!!\n{err}\n{}", back_up(&path)))},
        }
    }
}

fn models_path() -> Option<PathBuf> {
    let path = dirs::config_dir()?.join("Catbar").join("models.toml");
    Some(path)
}

/// Moves a models file that can't be loaded out of the way, so the next save doesn't overwrite it.
fn back_up(path: &Path) -> String {
    let backup = path.with_extension("toml.bak");
    match std::fs::rename(path, &backup) {
        Ok(_) => { format!("Your old file was kept as {}", backup.display())},
        Err(_) => { String::from("Couldn't back it up. Saving models now would overwrite it.")},
    }
}

pub fn model(args: &str, app: &mut App) -> String {
    let (subcommand, params) = args.split_once(' ').unwrap_or((args, ""));
    match subcommand.trim() {
        "add" => { create(app)},
        "info" => { info(params, app)},
        "remove" => { remove(params, app)},
        _ => {
            app.menu = Some(Menu {
                title: String::from("Model manage: "),
                items: vec![
                    MenuItem::from("Add a new model to the list", "/model add"),
                    MenuItem::from("Show your list of models", "/model info")
                ],
                selected: 0
            });
            String::from("")
        }
    }
}

fn remove(args: &str, app: &mut App) -> String {
    if app.model_list.models.is_empty() {
        return String::from("No models in list.")
    }
    let mut items: Vec<MenuItem> = Vec::new();
    let model_name = args.trim();
    for (i, model) in app.model_list.models.iter().enumerate() {
        if model.name() == model_name {
            app.model_list.models.remove(i);
            app.model_list.save();
            return String::from(format!("Succesfully removed {} from your list.", model_name))
        }
        items.push(MenuItem::from(model.name(), &format!("/model remove {}", model.name())));
    };

    app.menu = Some(Menu {
        title: String::from("Whitch model to remove?"),
        items: items,
        selected: 0 
    });
    String::from("")
}

pub fn create(app: &mut App) -> String {
    app.model_list.models = vec![
        AnyModel::Local(LocalModel::new("Whiskers", "Plans the work and splits it into steps", Job::Planner, Team::Main, "", "echo whiskers")),
        AnyModel::Local(LocalModel::new("Mittens", "Writes the code", Job::Implementer, Team::Main, "", "echo mittens")),
        AnyModel::Local(LocalModel::new("Shadow", "Tests the code and reports bugs", Job::Tester, Team::Main, "", "echo shadow"))
    ];
    app.model_list.save();
    String::from("Karp")
}

pub fn info(args: &str, app: &mut App) -> String {
    if app.model_list.models.is_empty() {
        return String::from("No models in list.")
    }
    let mut items: Vec<MenuItem> = Vec::new();
    let model_name = args.trim();
    for model in &app.model_list.models {
        if model.name() == model_name {
            return model.display()
        }
        items.push(MenuItem::from(model.name(), &format!("/model info {}", model.name())));
    };

    app.menu = Some(Menu {
        title: String::from("Whitch model's info would youl ike to see?"),
        items: items,
        selected: 0 
    });
    String::from("")
}