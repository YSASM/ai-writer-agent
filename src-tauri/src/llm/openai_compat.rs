use super::types::{ChatMessage, ChatResponse};
use futures_util::StreamExt;
use serde::Deserialize;

#[derive(Deserialize)]
struct ApiResponse {
    choices: Vec<Choice>,
    model: Option<String>,
}

#[derive(Deserialize)]
struct Choice {
    #[serde(default)]
    message: Option<ChoiceMessage>,
    #[serde(default)]
    delta: Option<ChoiceMessage>,
}

#[derive(Deserialize)]
struct ChoiceMessage {
    #[serde(default)]
    content: String,
}

#[derive(Deserialize)]
struct StreamChunk {
    choices: Vec<Choice>,
    #[allow(dead_code)]
    model: Option<String>,
}

fn append_incremental<F>(full: &mut String, incoming: &str, mut on_chunk: F)
where
    F: FnMut(&str),
{
    if incoming.is_empty() {
        return;
    }
    // 某些兼容实现会把「累计文本」放在 delta.content；这里统一转成增量。
    // 注意：不要做激进重叠裁剪，否则会吞掉正常增量字符。
    let delta = if incoming.starts_with(full.as_str()) {
        incoming[full.len()..].to_string()
    } else if full.ends_with(incoming) {
        // 同一片段被重复推送，忽略本次。
        String::new()
    } else {
        incoming.to_string()
    };
    if delta.is_empty() {
        return;
    }
    full.push_str(&delta);
    on_chunk(&delta);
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
    let url = format!("{}/chat/completions", base_url.trim_end_matches('/'));

    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(timeout_secs))
        .build()?;

    let body = serde_json::json!({
        "model": model,
        "messages": messages,
        "temperature": temperature,
        "max_tokens": max_tokens,
    });

    let res = client
        .post(&url)
        .header("Authorization", format!("Bearer {}", api_key))
        .header("Content-Type", "application/json")
        .json(&body)
        .send()
        .await?;

    let status = res.status();
    let text = res.text().await?;
    if !status.is_success() {
        anyhow::bail!("LLM HTTP {}: {}", status, text);
    }

    let parsed: ApiResponse = serde_json::from_str(&text)?;
    let content = parsed
        .choices
        .into_iter()
        .next()
        .and_then(|c| c.message.map(|m| m.content))
        .unwrap_or_default();

    Ok(ChatResponse {
        content,
        model: parsed.model.unwrap_or_else(|| model.to_string()),
        provider_id: "openai_compat".to_string(),
    })
}

/// 流式；每收到 delta 调用 `on_chunk`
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
    let url = format!("{}/chat/completions", base_url.trim_end_matches('/'));
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(timeout_secs))
        .build()?;

    let body = serde_json::json!({
        "model": model,
        "messages": messages,
        "temperature": temperature,
        "max_tokens": max_tokens,
        "stream": true,
    });

    let res = client
        .post(&url)
        .header("Authorization", format!("Bearer {}", api_key))
        .header("Content-Type", "application/json")
        .json(&body)
        .send()
        .await?;

    let status = res.status();
    if !status.is_success() {
        let text = res.text().await?;
        anyhow::bail!("LLM HTTP {}: {}", status, text);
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
            let line_block = buffer[..pos].to_string();
            buffer = buffer[pos + 2..].to_string();
            for line in line_block.lines() {
                let line = line.trim();
                if !line.starts_with("data:") {
                    continue;
                }
                let data = line.trim_start_matches("data:").trim();
                if data == "[DONE]" {
                    continue;
                }
                if let Ok(parsed) = serde_json::from_str::<StreamChunk>(data) {
                    if let Some(choice) = parsed.choices.into_iter().next() {
                        let delta = choice
                            .delta
                            .map(|m| m.content)
                            .unwrap_or_default();
                        if !delta.is_empty() {
                            append_incremental(&mut full, &delta, |d| on_chunk(d));
                        }
                    }
                }
            }
        }
    }

    Ok(ChatResponse {
        content: full,
        model: model.to_string(),
        provider_id: "openai_compat".to_string(),
    })
}
