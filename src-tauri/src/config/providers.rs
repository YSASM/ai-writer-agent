use serde::Serialize;

use super::{LlmConfig, Provider};

#[derive(Debug, Clone, Serialize)]
pub struct ProviderPreset {
    pub id: String,
    pub label: String,
    pub kind: String,
    pub base_url: String,
    pub default_model: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct ApiKeyEntry {
    pub ref_name: String,
    pub label: String,
    pub provider_id: String,
    pub kind: String,
    pub base_url: String,
    pub configured: bool,
}

fn preset(
    id: &str,
    label: &str,
    kind: &str,
    base_url: &str,
    default_model: &str,
) -> ProviderPreset {
    ProviderPreset {
        id: id.to_string(),
        label: label.to_string(),
        kind: kind.to_string(),
        base_url: base_url.to_string(),
        default_model: default_model.to_string(),
    }
}

pub fn provider_presets() -> Vec<ProviderPreset> {
    vec![
        // —— 国际主流 ——
        preset(
            "openai",
            "OpenAI",
            "openai_compat",
            "https://api.openai.com/v1",
            "gpt-4o-mini",
        ),
        preset(
            "anthropic",
            "Anthropic Claude",
            "anthropic",
            "https://api.anthropic.com",
            "claude-sonnet-4-20250514",
        ),
        preset(
            "google",
            "Google Gemini",
            "google",
            "https://generativelanguage.googleapis.com",
            "gemini-2.0-flash",
        ),
        preset(
            "xai",
            "xAI Grok",
            "openai_compat",
            "https://api.x.ai/v1",
            "grok-2-latest",
        ),
        preset(
            "mistral",
            "Mistral AI",
            "openai_compat",
            "https://api.mistral.ai/v1",
            "mistral-small-latest",
        ),
        preset(
            "groq",
            "Groq",
            "openai_compat",
            "https://api.groq.com/openai/v1",
            "llama-3.3-70b-versatile",
        ),
        preset(
            "openrouter",
            "OpenRouter",
            "openai_compat",
            "https://openrouter.ai/api/v1",
            "openai/gpt-4o-mini",
        ),
        preset(
            "cohere",
            "Cohere",
            "openai_compat",
            "https://api.cohere.com/v2",
            "command-r-plus",
        ),
        // —— 国内 / 中文生态 ——
        preset(
            "deepseek",
            "DeepSeek",
            "openai_compat",
            "https://api.deepseek.com/v1",
            "deepseek-chat",
        ),
        preset(
            "volcengine",
            "火山引擎（方舟）",
            "openai_compat",
            "https://ark.cn-beijing.volces.com/api/v3",
            "doubao-1-5-pro-32k",
        ),
        preset(
            "moonshot",
            "月之暗面 Kimi",
            "openai_compat",
            "https://api.moonshot.cn/v1",
            "moonshot-v1-8k",
        ),
        preset(
            "zhipu",
            "智谱 GLM",
            "openai_compat",
            "https://open.bigmodel.cn/api/paas/v4",
            "glm-4-flash",
        ),
        preset(
            "dashscope",
            "阿里通义千问",
            "openai_compat",
            "https://dashscope.aliyuncs.com/compatible-mode/v1",
            "qwen-plus",
        ),
        preset(
            "siliconflow",
            "硅基流动",
            "openai_compat",
            "https://api.siliconflow.cn/v1",
            "deepseek-ai/DeepSeek-V3",
        ),
        preset(
            "baichuan",
            "百川智能",
            "openai_compat",
            "https://api.baichuan-ai.com/v1",
            "Baichuan4",
        ),
        preset(
            "minimax",
            "MiniMax",
            "openai_compat",
            "https://api.minimaxi.com/v1",
            "abab6.5s-chat",
        ),
        preset(
            "lingyi",
            "零一万物",
            "openai_compat",
            "https://api.lingyiwanwu.com/v1",
            "yi-lightning",
        ),
        // —— 本地 ——
        preset(
            "ollama",
            "Ollama（本地）",
            "openai_compat",
            "http://127.0.0.1:11434/v1",
            "llama3.2",
        ),
    ]
}

pub fn preset_by_id(id: &str) -> Option<ProviderPreset> {
    provider_presets().into_iter().find(|p| p.id == id)
}

pub fn ensure_provider(cfg: &mut LlmConfig, preset: &ProviderPreset) {
    cfg.providers.insert(
        preset.id.clone(),
        Provider {
            kind: preset.kind.clone(),
            base_url: Some(preset.base_url.clone()),
            api_key_ref: Some(preset.id.clone()),
        },
    );
}

pub fn list_api_key_entries() -> anyhow::Result<Vec<ApiKeyEntry>> {
    let cfg = super::load()?;
    let presets = provider_presets();
    let mut out = Vec::new();

    for preset in presets {
        let configured = crate::secrets::get_api_key(&preset.id)?
            .filter(|k| !k.is_empty())
            .is_some();
        if !configured {
            continue;
        }
        let base_url = cfg
            .providers
            .get(&preset.id)
            .and_then(|p| p.base_url.clone())
            .unwrap_or(preset.base_url.clone());
        out.push(ApiKeyEntry {
            ref_name: preset.id.clone(),
            label: preset.label.clone(),
            provider_id: preset.id.clone(),
            kind: preset.kind.clone(),
            base_url,
            configured: true,
        });
    }
    Ok(out)
}
