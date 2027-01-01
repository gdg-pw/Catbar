use super::{Config, config_path};

pub fn save_config(config: &Config) -> Result<(), String> {
    let path = config_path()?;
    let contents = match toml::to_string_pretty(config) {
        Ok(contents) => contents,
        Err(err) => return Err(format!("Failed to serialize the config: {err}")),
    };
    if let Some(folder) = path.parent() {
        if let Err(err) = std::fs::create_dir_all(folder) {
            return Err(format!("Failed to create the config folder: {err}"))
        }
    }
    match std::fs::write(path, contents) {
        Ok(_) => Ok(()),
        Err(err) => Err(format!("Failed to save the config: {err}")),
    }
}
