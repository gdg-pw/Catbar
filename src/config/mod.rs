mod load;
mod save;

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

pub use load::load_config;
pub use save::save_config;

/// Everything stored in config.toml.
#[derive(Deserialize, Serialize, Default)]
pub struct Config {
    /// Name of the model that answers typed messages.
    pub righthand: Option<String>
}

/// config.toml, next to the models folder.
fn config_path() -> Result<PathBuf, String> {
    match dirs::config_dir() {
        Some(path) => Ok(path.join("Catbar").join("config.toml")),
        None => Err(String::from("!!! No config directory found !!!")),
    }
}
