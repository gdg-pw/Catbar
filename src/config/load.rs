use std::io::ErrorKind;
use std::path::Path;

use super::{Config, config_path, save_config};

/// Loads the config, or creates a new one if there is none.
/// If something goes wrong, returns an empty config and the error to show.
pub fn load_config() -> (Config, Option<String>) {
    let path = match config_path() {
        Ok(path) => path,
        Err(message) => return (Config::default(), Some(message)),
    };
    let problem = match std::fs::read_to_string(&path) {
        Ok(contents) => match toml::from_str(&contents) {
            Ok(config) => return (config, None),
            Err(err) => err.to_string(),
        },
        // First run: there is no config yet.
        Err(err) if err.kind() == ErrorKind::NotFound => {
            return (Config::default(), save_config(&Config::default()).err())
        },
        // The file isn't even text.
        Err(err) if err.kind() == ErrorKind::InvalidData => err.to_string(),
        Err(err) => return (Config::default(), Some(format!("Failed to read the config: {err}"))),
    };
    let message = format!("!!! Config file corrupted !!!\n{problem}\n{}", replace_corrupted(&path));
    (Config::default(), Some(message))
}

/// Moves a corrupted config to config.toml.bak and creates a new one in its place.
fn replace_corrupted(path: &Path) -> String {
    let backup = path.with_extension("toml.bak");
    if let Err(err) = std::fs::rename(path, &backup) {
        return format!("Couldn't back it up: {err}")
    }
    match save_config(&Config::default()) {
        Ok(_) => format!("Your old config was kept as {}", backup.display()),
        Err(message) => message,
    }
}
