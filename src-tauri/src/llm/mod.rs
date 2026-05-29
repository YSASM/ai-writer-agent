mod anthropic;
mod google;
mod list_models;
mod messages;
mod openai_compat;
mod types;

pub use list_models::list_provider_models;

pub use types::{ChatMessage, ChatRequest, ChatResponse};

use std::sync::atomic::AtomicBool;

use crate::config::{LlmConfig, Profile, Provider};

pub async fn chat_for_profile(
    cfg: &LlmConfig,
    profile: &Profile,
    provider: &Provider,
    messages: Vec<ChatMessage>,
) -> anyhow::Result<ChatResponse> {
    let api_key = resolve_api_key(provider)?;
    let temp = profile.temperature.unwrap_or(cfg.defaults.temperature);
    let max_tokens = cfg.defaults.max_tokens;
    let timeout = cfg.defaults.timeout_secs;

    match provider.kind.as_str() {
        "openai_compat" => {
            let base = provider
                .base_url
                .as_deref()
                .unwrap_or("https://api.openai.com/v1");
            openai_compat::chat(
                base,
                &api_key,
                &profile.model,
                temp,
                max_tokens,
                timeout,
                messages,
            )
            .await
        }
        "anthropic" => {
            let base = provider
                .base_url
                .as_deref()
                .unwrap_or("https://api.anthropic.com");
            anthropic::chat(
                base,
                &api_key,
                &profile.model,
                temp,
                max_tokens,
                timeout,
                messages,
            )
            .await
        }
        "google" => {
            let base = provider.base_url.as_deref().unwrap_or(
                "https://generativelanguage.googleapis.com",
            );
            google::chat(
                base,
                &api_key,
                &profile.model,
                temp,
                max_tokens,
                timeout,
                messages,
            )
            .await
        }
        other => anyhow::bail!("unknown provider kind: {}", other),
    }
}

pub async fn chat_stream_for_profile<F>(
    cfg: &LlmConfig,
    profile: &Profile,
    provider: &Provider,
    messages: Vec<ChatMessage>,
    cancel: Option<&AtomicBool>,
    on_chunk: F,
) -> anyhow::Result<ChatResponse>
where
    F: FnMut(&str),
{
    let api_key = resolve_api_key(provider)?;
    let temp = profile.temperature.unwrap_or(cfg.defaults.temperature);
    let max_tokens = cfg.defaults.max_tokens;
    let timeout = cfg.defaults.timeout_secs;

    match provider.kind.as_str() {
        "openai_compat" => {
            let base = provider
                .base_url
                .as_deref()
                .unwrap_or("https://api.openai.com/v1");
            openai_compat::chat_stream(
                base,
                &api_key,
                &profile.model,
                temp,
                max_tokens,
                timeout,
                messages,
                cancel,
                on_chunk,
            )
            .await
        }
        "anthropic" => {
            let base = provider
                .base_url
                .as_deref()
                .unwrap_or("https://api.anthropic.com");
            anthropic::chat_stream(
                base,
                &api_key,
                &profile.model,
                temp,
                max_tokens,
                timeout,
                messages,
                cancel,
                on_chunk,
            )
            .await
        }
        "google" => {
            let base = provider.base_url.as_deref().unwrap_or(
                "https://generativelanguage.googleapis.com",
            );
            google::chat_stream(
                base,
                &api_key,
                &profile.model,
                temp,
                max_tokens,
                timeout,
                messages,
                cancel,
                on_chunk,
            )
            .await
        }
        other => anyhow::bail!("stream not supported for provider kind '{}'", other),
    }
}

pub(crate) fn resolve_api_key(provider: &Provider) -> anyhow::Result<String> {
    if let Some(ref_name) = &provider.api_key_ref {
        if ref_name == "none" {
            return Ok("ollama".to_string());
        }
        if let Some(k) = crate::secrets::get_api_key(ref_name)? {
            return Ok(k);
        }
        let env_key = ref_name.to_uppercase().replace('-', "_");
        if let Ok(v) = std::env::var(&env_key) {
            return Ok(v);
        }
        if let Ok(v) = std::env::var(format!("{}_API_KEY", env_key)) {
            return Ok(v);
        }
        anyhow::bail!(
            "no API key for '{}': set keyring or env {}",
            ref_name,
            env_key
        );
    }
    anyhow::bail!("provider has no api_key_ref")
}
