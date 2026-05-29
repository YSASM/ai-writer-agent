use super::messages::split_system;
use super::types::{ChatMessage, ChatResponse};
use futures_util::StreamExt;
use serde::Deserialize;

#[derive(Deserialize)]
struct MessagesResponse {
    content: Vec<ContentBlock>,
    model: String,
}

#[derive(Deserialize)]
struct ContentBlock {
    #[serde(rename = "type")]
    block_type: String,
    text: Option<String>,
}

#[derive(Deserialize)]
struct StreamEvent {
    #[serde(rename = "type")]
    event_type: String,
    delta: Option<StreamDelta>,
}

#[derive(Deserialize)]
struct StreamDelta {
    #[serde(rename = "type")]
    delta_type: String,
    text: Option<String>,
}

fn messages_url(base_url: &str) -> String {
    let base = base_url.trim_end_matches('/');
    if base.ends_with("/v1") {
        format!("{base}/messages")
    } else {
        format!("{base}/v1/messages")
    }
}

pub async fn chat(
    base_url: &str,
    api_key: &str,
    model: &str,
    temperature: f32,
    max_tokens: u32,
    timeout_secs: u64,
    messages: Vec<ChatMessage>,
) -> anyhow::Result<ChatResponse> {
    let url = messages_url(base_url);
    let mut body = serde_json::json!({
        "model": model,
        "max_tokens": max_tokens,
        "temperature": temperature,
        "stream": false,
    });
    let (system, rest) = split_system(messages);
    let api_messages: Vec<serde_json::Value> = rest
        .into_iter()
        .map(|m| {
            let role = if m.role == "assistant" {
                "assistant"
            } else {
                "user"
            };
            serde_json::json!({ "role": role, "content": m.content })
        })
        .collect();
    body["messages"] = serde_json::Value::Array(api_messages);
    if let Some(sys) = system {
        body["system"] = serde_json::Value::String(sys);
    }

    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(timeout_secs))
        .build()?;

    let res = client
        .post(&url)
        .header("x-api-key", api_key)
        .header("anthropic-version", "2023-06-01")
        .header("content-type", "application/json")
        .json(&body)
        .send()
        .await?;

    let status = res.status();
    let text = res.text().await?;
    if !status.is_success() {
        anyhow::bail!("Anthropic HTTP {}: {}", status, text);
    }

    let parsed: MessagesResponse = serde_json::from_str(&text)?;
    let content = parsed
        .content
        .into_iter()
        .filter(|b| b.block_type == "text")
        .filter_map(|b| b.text)
        .collect::<Vec<_>>()
        .join("");

    Ok(ChatResponse {
        content,
        model: parsed.model,
        provider_id: "anthropic".to_string(),
    })
}

pub async fn chat_stream<F>(
    base_url: &str,
    api_key: &str,
    model: &str,
    temperature: f32,
    max_tokens: u32,
    timeout_secs: u64,
    messages: Vec<ChatMessage>,
    cancel: Option<&std::sync::atomic::AtomicBool>,
    mut on_chunk: F,
) -> anyhow::Result<ChatResponse>
where
    F: FnMut(&str),
{
    let url = messages_url(base_url);
    let (system, rest) = split_system(messages);
    let api_messages: Vec<serde_json::Value> = rest
        .into_iter()
        .map(|m| {
            let role = if m.role == "assistant" {
                "assistant"
            } else {
                "user"
            };
            serde_json::json!({ "role": role, "content": m.content })
        })
        .collect();
    let mut body = serde_json::json!({
        "model": model,
        "max_tokens": max_tokens,
        "temperature": temperature,
        "messages": api_messages,
        "stream": true,
    });
    if let Some(sys) = system {
        body["system"] = serde_json::Value::String(sys);
    }

    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(timeout_secs))
        .build()?;

    let res = client
        .post(&url)
        .header("x-api-key", api_key)
        .header("anthropic-version", "2023-06-01")
        .header("content-type", "application/json")
        .header("accept", "text/event-stream")
        .json(&body)
        .send()
        .await?;

    let status = res.status();
    if !status.is_success() {
        let text = res.text().await?;
        anyhow::bail!("Anthropic HTTP {}: {}", status, text);
    }

    let mut full = String::new();
    let mut stream = res.bytes_stream();
    let mut buffer = String::new();

    while let Some(item) = stream.next().await {
        if let Some(c) = cancel {
            if c.load(std::sync::atomic::Ordering::SeqCst) {
                anyhow::bail!("请求已取消");
            }
        }
        let chunk = item?;
        buffer.push_str(&String::from_utf8_lossy(&chunk));
        while let Some(pos) = buffer.find("\n\n") {
            let block = buffer[..pos].to_string();
            buffer = buffer[pos + 2..].to_string();
            for line in block.lines() {
                let line = line.trim();
                if let Some(data) = line.strip_prefix("data:") {
                    let data = data.trim();
                    if data.is_empty() {
                        continue;
                    }
                    if let Ok(ev) = serde_json::from_str::<StreamEvent>(data) {
                        if ev.event_type == "content_block_delta" {
                            if let Some(delta) = ev.delta {
                                if delta.delta_type == "text_delta" {
                                    if let Some(t) = delta.text {
                                        if !t.is_empty() {
                                            full.push_str(&t);
                                            on_chunk(&t);
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    Ok(ChatResponse {
        content: full,
        model: model.to_string(),
        provider_id: "anthropic".to_string(),
    })
}
