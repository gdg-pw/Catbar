pub mod base;
pub mod git;
pub mod model;

pub const COMMANDS: &[(&str, &str)] = &[
    ("/help", "shows help menu"),
    ("/setup", "guides through app setup"),
    ("/clear", "clears the console"),
    ("/gitinit", "initiates a local git"),
    ("/model", "manage models"),
    ("/help base", "shows basic terminal commands"),
    ("/help model", "helps with commands related to models"),
    ("/model add", "add a new model"),
    ("/model import", "import local models"),
    ("/model righthand", "choose the model that answers you"),
    ("/model info", "show info about a model"),
    ("/model remove", "remove a model from the list")
];