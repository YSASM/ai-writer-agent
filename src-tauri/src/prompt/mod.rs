use std::fs;

use crate::paths;
use crate::project;

pub fn load_role_skill(skill_id: &str) -> anyhow::Result<String> {
    let path = paths::skills_root().join(skill_id).join("SKILL.md");
    let raw = fs::read_to_string(&path)
        .map_err(|e| anyhow::anyhow!("skill not found {}: {}", skill_id, e))?;
    Ok(strip_frontmatter_pub(&raw))
}

pub fn strip_frontmatter_pub(raw: &str) -> String {
    strip_frontmatter(raw)
}

fn strip_frontmatter(raw: &str) -> String {
    if raw.starts_with("---") {
        if let Some(end) = raw[3..].find("---") {
            return raw[3 + end + 3..].trim_start().to_string();
        }
    }
    raw.to_string()
}

pub fn context_pack(slug: &str) -> anyhow::Result<String> {
    let meta = project::get_meta(slug)?;
    let mut parts = vec![
        format!(
            "书名：{} | 题材：{} | 人称：{} | 阶段：{}",
            meta.title, meta.genre, meta.pov, meta.phase
        ),
        format!("风格：{}", meta.tone),
    ];

    let story = project::read_text_file(slug, "story-so-far.md")?;
    if !story.trim().is_empty() {
        let excerpt: String = story.chars().take(4000).collect();
        parts.push(format!("## 剧情摘要\n{excerpt}"));
    }

    let world = project::read_text_file(slug, "bible/world.md")?;
    if !world.trim().is_empty() {
        let excerpt: String = world.chars().take(3000).collect();
        parts.push(format!("## 世界观摘录\n{excerpt}"));
    }

    let chapters = project::list_chapters(slug)?;
    if !chapters.is_empty() {
        let lines: Vec<String> = chapters
            .iter()
            .map(|c| format!("- {} [{}] {} — {}", c.id, c.status, c.title, c.premise))
            .collect();
        parts.push(format!("## 章表\n{}", lines.join("\n")));
    }

    Ok(parts.join("\n\n"))
}

pub fn build_system_prompt(skill_id: &str, slug: Option<&str>) -> anyhow::Result<String> {
    let skill = load_role_skill(skill_id)?;
    let extra = match slug {
        Some(s) => context_pack(s)?,
        None => "（未选择项目）".to_string(),
    };
    Ok(format!("{skill}\n\n---\n\n## 项目上下文\n\n{extra}"))
}
