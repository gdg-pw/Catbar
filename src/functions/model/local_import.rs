use std::time::Duration;

use serde::Deserialize;

use super::model::{AnyModel, LocalModel, Model, model_names, name_taken, save_model};

const OLLAMA_PORT: &str = "11434";
const TIMEOUT: Duration = Duration::from_secs(3);

#[derive(Deserialize)]
struct OllamaList {
    models: Vec<OllamaModel>
}

#[derive(Deserialize)]
struct OllamaModel {
    name: String,
    #[serde(default)]
    details: OllamaDetails
}

/// Ollama leaves out or empties the details it doesn't know.
#[derive(Deserialize, Default)]
#[serde(default)]
struct OllamaDetails {
    parent_model: String,
    family: String,
    parameter_size: String,
    context_length: Option<u64>
}

impl OllamaDetails {
    /// One line per known detail.
    fn description(&self) -> String {
        let context_length = self.context_length.map(|length| format!("{length} tokens")).unwrap_or_default();
        let details = [
            ("Parent model", &self.parent_model),
            ("Family", &self.family),
            ("Parameter size", &self.parameter_size),
            ("Context length", &context_length)
        ];
        let lines: Vec<String> = details.iter()
            .filter(|(_, value)| !value.is_empty())
            .map(|(label, value)| format!("{label}: {value}"))
            .collect();
        if lines.is_empty() { return String::from("Imported from Ollama")}
        lines.join("\n")
    }
}

/// Saves every model installed in Ollama to the list. Models already in it are left alone.
pub fn import_ollama() -> Result<String, String> {
    let found = ollama_models(OLLAMA_PORT)?;
    if found.is_empty() {
        return Ok(String::from("Reached Ollama, but it has no models installed."))
    }
    let mut existing = model_names()?;
    let mut lines = vec![String::from("Reached Ollama. Models found:")];
    for model in found {
        let name = file_name(&model.name);
        if name_taken(&name, &existing) {
            lines.push(format!("  {name} (already in your list)"));
            continue
        }
        let command = format!("ollama run {}", model.name);
        save_model(&AnyModel::Local(LocalModel::new(&name, &model.details.description(), "", OLLAMA_PORT, &command)))?;
        lines.push(format!("  {name}"));
        existing.push(name);
    }
    Ok(lines.join("\n"))
}

/// Asks the local Ollama server for its installed models.
fn ollama_models(port: &str) -> Result<Vec<OllamaModel>, String> {
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(TIMEOUT))
        .proxy(None)
        .build()
        .into();
    // 127.0.0.1 is localhost, without the slow IPv6 attempt on Windows.
    let mut response = match agent.get(format!("http://127.0.0.1:{port}/api/tags")).call() {
        Ok(response) => response,
        // Any 4xx or 5xx answer.
        Err(ureq::Error::StatusCode(code)) => {
            return Err(format!("Ollama couldn't be reached: localhost:{port} answered with error {code}."))
        },
        Err(err) => {
            return Err(format!("Ollama couldn't be reached on localhost:{port}. Is it running?\n{err}"))
        },
    };
    match response.body_mut().read_json::<OllamaList>() {
        Ok(list) => Ok(list.models),
        Err(err) => Err(format!("Ollama answered with something unexpected: {err}")),
    }
}

/// Ollama names like "qwen3:8b" have characters that filenames can't.
fn file_name(tag: &str) -> String {
    tag.chars().map(|ch| if ch.is_alphanumeric() || "-_.".contains(ch) { ch } else { '-' }).collect()
}
