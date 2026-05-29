use serde::Deserialize;

use crate::config::Provider;

use super::resolve_api_key;

#[derive(Debug, Deserialize)]
struct OpenAiModelsResponse {
    data: Vec<OpenAiModelEntry>,
}

#[derive(Debug, Deserialize)]
struct OpenAiModelEntry {
    id: String,
}

#[derive(Debug, Deserialize)]
struct AnthropicModelsResponse {
    data: Vec<AnthropicModelEntry>,
}

#[derive(Debug, Deserialize)]
struct AnthropicModelEntry {
    id: String,
}

#[derive(Debug, Deserialize)]
struct GoogleModelsResponse {
    models: Vec<GoogleModelEntry>,
}

#[derive(Debug, Deserialize)]
struct GoogleModelEntry {
    name: String,
    #[serde(default)]
    supported_generation_methods: Option<Vec<String>>,
}

pub async fn list_provider_models(provider: &Provider) -> anyhow::Result<Vec<String>> {
    let api_key = resolve_api_key(provider)?;
    let mut models = match provider.kind.as_str() {
        "openai_compat" => list_openai_compat(provider, &api_key).await?,
        "anthropic" => list_anthropic(provider, &api_key).await?,
        "google" => list_google(provider, &api_key).await?,
        other => anyhow::bail!("暂不支持列出模型: provider kind '{}'", other),
    };
    models.sort();
    models.dedup();
    Ok(models)
}

async fn list_openai_compat(provider: &Provider, api_key: &str) -> anyhow::Result<Vec<String>> {
    let base = provider
        .base_url
        .as_deref()
        .unwrap_or("https://api.openai.com/v1");
    let url = format!("{}/models", base.trim_end_matches('/'));
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(60))
        .build()?;
    let res = client
        .get(&url)
        .bearer_auth(api_key)
        .send()
        .await?;
    let status = res.status();
    let body = res.text().await?;
    if !status.is_success() {
        anyhow::bail!("HTTP {}: {}", status, body.chars().take(400).collect::<String>());
    }
    let parsed: OpenAiModelsResponse = serde_json::from_str(&body)?;
    Ok(parsed
        .data
        .into_iter()
        .map(|m| m.id)
        .filter(|id| is_openai_compat_chat_model(id))
        .collect())
}

fn is_openai_compat_chat_model(id: &str) -> bool {
    let lower = id.to_lowercase();
    const SKIP: &[&str] = &[
        "embed",
        "embedding",
        "whisper",
        "tts",
        "dall-e",
        "dalle",
        "audio",
        "realtime",
        "transcribe",
        "moderation",
        "sora",
    ];
    !lower.is_empty() && !SKIP.iter().any(|s| lower.contains(s))
}

async fn list_anthropic(provider: &Provider, api_key: &str) -> anyhow::Result<Vec<String>> {
    let base = provider
        .base_url
        .as_deref()
        .unwrap_or("https://api.anthropic.com");
    let url = format!("{}/v1/models", base.trim_end_matches('/'));
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(60))
        .build()?;
    let res = client
        .get(&url)
        .header("x-api-key", api_key)
        .header("anthropic-version", "2023-06-01")
        .send()
        .await?;
    let status = res.status();
    let body = res.text().await?;
    if !status.is_success() {
        anyhow::bail!("HTTP {}: {}", status, body.chars().take(400).collect::<String>());
    }
    let parsed: AnthropicModelsResponse = serde_json::from_str(&body)?;
    Ok(parsed.data.into_iter().map(|m| m.id).collect())
}

async fn list_google(provider: &Provider, api_key: &str) -> anyhow::Result<Vec<String>> {
    let base = provider
        .base_url
        .as_deref()
        .unwrap_or("https://generativelanguage.googleapis.com");
    let url = format!(
        "{}/v1beta/models?key={}",
        base.trim_end_matches('/'),
        api_key
    );
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(60))
        .build()?;
    let res = client.get(&url).send().await?;
    let status = res.status();
    let body = res.text().await?;
    if !status.is_success() {
        anyhow::bail!("HTTP {}: {}", status, body.chars().take(400).collect::<String>());
    }
    let parsed: GoogleModelsResponse = serde_json::from_str(&body)?;
    Ok(parsed
        .models
        .into_iter()
        .filter(|m| {
            m.supported_generation_methods
                .as_ref()
                .map(|methods| methods.iter().any(|x| x == "generateContent"))
                .unwrap_or(true)
        })
        .map(|m| {
            m.name
                .strip_prefix("models/")
                .unwrap_or(&m.name)
                .to_string()
        })
        .filter(|id| {
            let l = id.to_lowercase();
            l.contains("gemini") || l.contains("learnlm")
        })
        .collect())
}
