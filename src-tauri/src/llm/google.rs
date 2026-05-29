use super::messages::split_system;
use super::types::{ChatMessage, ChatResponse};
use futures_util::StreamExt;
use serde::Deserialize;

#[derive(Deserialize)]
struct GenerateResponse {
    candidates: Option<Vec<Candidate>>,
    #[serde(rename = "modelVersion")]
    model_version: Option<String>,
}

#[derive(Deserialize)]
struct Candidate {
    content: Option<CandidateContent>,
}

#[derive(Deserialize)]
struct CandidateContent {
    parts: Option<Vec<Part>>,
}

#[derive(Deserialize)]
struct Part {
    text: Option<String>,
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
    let base = base_url
        .trim_end_matches('/')
        .trim_end_matches("/v1beta")
        .trim_end_matches("/v1");
    let url = format!(
        "{}/v1beta/models/{}:generateContent",
        base,
        model.trim_start_matches("models/")
    );

    let (system, rest) = split_system(messages);
    let contents: Vec<serde_json::Value> = rest
        .into_iter()
        .map(|m| {
            let role = if m.role == "assistant" { "model" } else { "user" };
            serde_json::json!({
                "role": role,
                "parts": [{ "text": m.content }],
            })
        })
        .collect();

    let mut body = serde_json::json!({
        "contents": contents,
        "generationConfig": {
            "temperature": temperature,
            "maxOutputTokens": max_tokens,
        },
    });
    if let Some(sys) = system {
        body["systemInstruction"] = serde_json::json!({
            "parts": [{ "text": sys }],
        });
    }

    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(timeout_secs))
        .build()?;

    let res = client
        .post(&url)
        .header("x-goog-api-key", api_key)
        .header("content-type", "application/json")
        .json(&body)
        .send()
        .await?;

    let status = res.status();
    let text = res.text().await?;
    if !status.is_success() {
        anyhow::bail!("Google Gemini HTTP {}: {}", status, text);
    }

    let parsed: GenerateResponse = serde_json::from_str(&text)?;
    let mut content = String::new();
    if let Some(candidates) = parsed.candidates {
        for c in candidates {
            if let Some(parts) = c.content.and_then(|cc| cc.parts) {
                for p in parts {
                    if let Some(t) = p.text {
                        content.push_str(&t);
                    }
                }
            }
        }
    }

    Ok(ChatResponse {
        content,
        model: parsed
            .model_version
            .unwrap_or_else(|| model.to_string()),
        provider_id: "google".to_string(),
    })
}

#[derive(Deserialize)]
struct StreamResponse {
    candidates: Option<Vec<Candidate>>,
}

fn append_incremental<F>(full: &mut String, incoming: &str, mut on_chunk: F)
where
    F: FnMut(&str),
{
    if incoming.is_empty() {
        return;
    }
    // Gemini SSE 在部分网关上会返回累计片段，这里做增量归一化。
    // 使用保守策略，避免误吞正常增量。
    let delta = if incoming.starts_with(full.as_str()) {
        incoming[full.len()..].to_string()
    } else if full.ends_with(incoming) {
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
    let base = base_url
        .trim_end_matches('/')
        .trim_end_matches("/v1beta")
        .trim_end_matches("/v1");
    let model_id = model.trim_start_matches("models/");
    let url = format!(
        "{}/v1beta/models/{}:streamGenerateContent?alt=sse",
        base, model_id
    );

    let (system, rest) = split_system(messages);
    let contents: Vec<serde_json::Value> = rest
        .into_iter()
        .map(|m| {
            let role = if m.role == "assistant" { "model" } else { "user" };
            serde_json::json!({
                "role": role,
                "parts": [{ "text": m.content }],
            })
        })
        .collect();

    let mut body = serde_json::json!({
        "contents": contents,
        "generationConfig": {
            "temperature": temperature,
            "maxOutputTokens": max_tokens,
        },
    });
    if let Some(sys) = system {
        body["systemInstruction"] = serde_json::json!({
            "parts": [{ "text": sys }],
        });
    }

    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(timeout_secs))
        .build()?;

    let res = client
        .post(&url)
        .header("x-goog-api-key", api_key)
        .header("content-type", "application/json")
        .json(&body)
        .send()
        .await?;

    let status = res.status();
    if !status.is_success() {
        let text = res.text().await?;
        anyhow::bail!("Google Gemini HTTP {}: {}", status, text);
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
        while let Some(pos) = buffer.find('\n') {
            let line = buffer[..pos].trim().to_string();
            buffer = buffer[pos + 1..].to_string();
            if !line.starts_with("data:") {
                continue;
            }
            let data = line.trim_start_matches("data:").trim();
            if data.is_empty() {
                continue;
            }
            if let Ok(parsed) = serde_json::from_str::<StreamResponse>(data) {
                if let Some(candidates) = parsed.candidates {
                    for c in candidates {
                        if let Some(parts) = c.content.and_then(|cc| cc.parts) {
                            for p in parts {
                                if let Some(t) = p.text {
                                    if !t.is_empty() {
                                        append_incremental(&mut full, &t, |d| on_chunk(d));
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
        provider_id: "google".to_string(),
    })
}
