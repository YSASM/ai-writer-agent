mod providers;

pub use providers::{ApiKeyEntry, ProviderPreset, ensure_provider, list_api_key_entries, preset_by_id, provider_presets};

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;

use crate::paths;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LlmConfig {
    #[serde(default)]
    pub defaults: Defaults,
    #[serde(default)]
    pub roles: HashMap<String, String>,
    #[serde(default)]
    pub profiles: HashMap<String, Profile>,
    #[serde(default)]
    pub providers: HashMap<String, Provider>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Defaults {
    #[serde(default = "default_temperature")]
    pub temperature: f32,
    #[serde(default = "default_max_tokens")]
    pub max_tokens: u32,
    #[serde(default = "default_timeout")]
    pub timeout_secs: u64,
}

fn default_temperature() -> f32 {
    0.7
}
fn default_max_tokens() -> u32 {
    8192
}
fn default_timeout() -> u64 {
    120
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Profile {
    pub provider_id: String,
    pub model: String,
    #[serde(default)]
    pub temperature: Option<f32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Provider {
    pub kind: String,
    #[serde(default)]
    pub base_url: Option<String>,
    #[serde(default)]
    pub api_key_ref: Option<String>,
}

impl Default for LlmConfig {
    fn default() -> Self {
        let mut providers = HashMap::new();
        providers.insert(
            "deepseek".to_string(),
            Provider {
                kind: "openai_compat".to_string(),
                base_url: Some("https://api.deepseek.com/v1".to_string()),
                api_key_ref: Some("deepseek".to_string()),
            },
        );
        providers.insert(
            "openai".to_string(),
            Provider {
                kind: "openai_compat".to_string(),
                base_url: Some("https://api.openai.com/v1".to_string()),
                api_key_ref: Some("openai".to_string()),
            },
        );
        providers.insert(
            "google".to_string(),
            Provider {
                kind: "google".to_string(),
                base_url: Some("https://generativelanguage.googleapis.com".to_string()),
                api_key_ref: Some("google".to_string()),
            },
        );
        let mut profiles = HashMap::new();
        profiles.insert(
            "writer".to_string(),
            Profile {
                provider_id: "deepseek".to_string(),
                model: "deepseek-chat".to_string(),
                temperature: Some(0.85),
            },
        );
        Self {
            defaults: Defaults::default(),
            roles: HashMap::new(),
            profiles,
            providers,
        }
    }
}

pub fn load() -> anyhow::Result<LlmConfig> {
    let path = paths::llm_config_path();
    if !path.exists() {
        let cfg = LlmConfig::default();
        save(&cfg)?;
        return Ok(cfg);
    }
    let text = fs::read_to_string(&path)?;
    let cfg: LlmConfig = serde_yaml::from_str(&text)?;
    Ok(cfg)
}

pub fn save(cfg: &LlmConfig) -> anyhow::Result<()> {
    let path = paths::llm_config_path();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let text = serde_yaml::to_string(cfg)?;
    fs::write(path, text)?;
    Ok(())
}

pub fn resolve_profile<'a>(cfg: &'a LlmConfig, role_skill: &str) -> anyhow::Result<(&'a Profile, &'a Provider)> {
    let profile_name = cfg
        .roles
        .get(role_skill)
        .cloned()
        .unwrap_or_else(|| "writer".to_string());
    let profile = cfg
        .profiles
        .get(&profile_name)
        .ok_or_else(|| anyhow::anyhow!("profile not found: {}", profile_name))?;
    let provider = cfg
        .providers
        .get(&profile.provider_id)
        .ok_or_else(|| anyhow::anyhow!("provider not found: {}", profile.provider_id))?;
    Ok((profile, provider))
}

pub fn copy_example_if_missing() -> anyhow::Result<()> {
    let path = paths::llm_config_path();
    if path.exists() {
        return Ok(());
    }
    let example = paths::repo_root()
        .join("skills")
        .join("_shared")
        .join("llm-config.example.yaml");
    if example.exists() {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::copy(example, &path)?;
    }
    Ok(())
}
