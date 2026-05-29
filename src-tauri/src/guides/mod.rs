use serde::{Deserialize, Serialize};
use std::fs;

use crate::paths;
use crate::prompt;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GuideInfo {
    pub id: String,
    pub name: String,
    pub species: String,
    pub title: String,
    pub style_label: String,
    pub style_hint: String,
    pub opening: String,
    pub portrait: String,
    pub portrait_fallback: String,
    pub accent: String,
    #[serde(default)]
    pub universal: bool,
}

#[derive(Debug, Deserialize)]
struct RegistryFile {
    guides: Vec<GuideInfo>,
}

pub fn list_guides() -> anyhow::Result<Vec<GuideInfo>> {
    let path = paths::skills_root().join("guides").join("registry.yaml");
    let text = fs::read_to_string(&path)?;
    let reg: RegistryFile = serde_yaml::from_str(&text)?;
    Ok(reg.guides)
}

pub fn get_guide(guide_id: &str) -> anyhow::Result<GuideInfo> {
    list_guides()?
        .into_iter()
        .find(|g| g.id == guide_id)
        .ok_or_else(|| anyhow::anyhow!("unknown guide: {}", guide_id))
}

pub fn load_persona_skill(guide_id: &str) -> anyhow::Result<String> {
    let path = paths::skills_root().join("guides").join(guide_id).join("SKILL.md");
    let raw = fs::read_to_string(&path)
        .map_err(|e| anyhow::anyhow!("guide skill not found {}: {}", guide_id, e))?;
    Ok(prompt::strip_frontmatter_pub(&raw))
}

pub fn build_intake_system(guide_id: &str) -> anyhow::Result<String> {
    let persona = load_persona_skill(guide_id)?;
    let intake = prompt::load_role_skill("novel-intake")?;
    let base = paths::skills_root()
        .join("guides")
        .join("_shared")
        .join("persona-base.md");
    let base_rules = fs::read_to_string(&base).unwrap_or_default();
    let guide = get_guide(guide_id)?;
    let role_line = if guide.universal {
        format!(
            "你当前身份：{name}（{species}·{title}），通晓酒馆全部文风，专为文风未定、世界观奇特或混搭实验性的作品引导。\n\
             对话中你的显示名是「{name}」。十问题意不变，可用多题材比喻衔接，勿强行锁死单一文风。",
            name = guide.name,
            species = guide.species,
            title = guide.title,
        )
    } else {
        format!(
            "你当前身份：{name}（{species}·{title}），擅长引导「{style}」类作品。\n\
             对话中你的显示名是「{name}」。",
            name = guide.name,
            species = guide.species,
            title = guide.title,
            style = guide.style_label,
        )
    };
    Ok(format!(
        "{base_rules}\n\n---\n\n{persona}\n\n---\n\n{intake}\n\n---\n\n{role_line}",
    ))
}
