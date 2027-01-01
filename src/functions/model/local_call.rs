use std::time::{Duration, Instant};

use anyhow::{Error, anyhow, bail};
use serde::{Deserialize, Serialize};

use crate::app::{ModelResponse, TokenUsage};

const CONNECT_TIMEOUT: Duration = Duration::from_secs(3);
/// Long, because a big model can take minutes to load and answer.
const ANSWER_TIMEOUT: Duration = Duration::from_secs(600);

#[derive(Serialize)]
struct ChatRequest<'a> {
    model: &'a str,
    messages: Vec<ChatMessage<'a>>,
    stream: bool
}

#[derive(Serialize)]
struct ChatMessage<'a> {
    role: &'a str,
    content: &'a str
}

#[derive(Deserialize)]
struct ChatResponse {
    message: ChatAnswer,
    prompt_eval_count: Option<u64>,
    eval_count: Option<u64>
}

#[derive(Deserialize)]
struct ChatAnswer {
    content: String
}

#[derive(Deserialize)]
struct ChatError {
    error: String
}

/// Sends one message to an Ollama model and waits for the whole answer.
pub fn call_ollama(port: &str, model: &str, context: &str, message: &str) -> Result<ModelResponse, Error> {
    let mut messages = Vec::new();
    if !context.is_empty() {
        messages.push(ChatMessage { role: "system", content: context });
    }
    messages.push(ChatMessage { role: "user", content: message });

    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_connect(Some(CONNECT_TIMEOUT))
        .timeout_global(Some(ANSWER_TIMEOUT))
        .proxy(None)
        .http_status_as_error(false) // Ollama explains its errors in the body.
        .build()
        .into();

    let start = Instant::now();
    let mut response = agent
        .post(format!("http://127.0.0.1:{port}/api/chat"))
        .send_json(ChatRequest { model, messages, stream: false })
        .map_err(|err| anyhow!("Ollama didn't answer on localhost:{port}: {err}"))?;

    let status = response.status();
    if !status.is_success() {
        let reason = match response.body_mut().read_json::<ChatError>() {
            Ok(body) => body.error,
            Err(_) => String::from("no reason given"),
        };
        bail!("Ollama answered with error {}: {reason}", status.as_u16())
    }

    let answer: ChatResponse = response.body_mut().read_json()
        .map_err(|err| anyhow!("Ollama answered with something unexpected: {err}"))?;
    let tokens = match (answer.prompt_eval_count, answer.eval_count) {
        (Some(input), Some(output)) => Some(TokenUsage { input, output }),
        _ => None,
    };
    Ok(ModelResponse {
        message: String::from(answer.message.content.trim()),
        elapsed: start.elapsed(),
        tokens
    })
}
