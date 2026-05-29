use serde::{Deserialize, Deserializer, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

use crate::paths;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NovelMeta {
    pub title: String,
    pub slug: String,
    #[serde(default)]
    pub genre: String,
    #[serde(default)]
    pub pov: String,
    #[serde(default)]
    pub tone: String,
    #[serde(default)]
    pub target_chapters: u32,
    #[serde(default)]
    pub words_per_chapter: u32,
    #[serde(default)]
    pub language: String,
    #[serde(default)]
    pub phase: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub guide_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NovelSummary {
    pub slug: String,
    pub title: String,
    pub phase: String,
    pub genre: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub guide_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChapterEntry {
    pub id: String,
    pub title: String,
    #[serde(default)]
    pub volume: String,
    pub pov: String,
    #[serde(deserialize_with = "de_string_or_seq")]
    pub premise: String,
    pub status: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DraftFileEntry {
    pub chapter_id: String,
    pub filename: String,
    pub version: u32,
}

#[derive(Debug, Serialize, Deserialize)]
struct ChaptersFile {
    chapters: Vec<ChapterEntry>,
}

/// 兼容 LLM 产出的 YAML：既允许 premise: "..."，也允许 premise: ["...", "..."]。
fn de_string_or_seq<'de, D>(deserializer: D) -> Result<String, D::Error>
where
    D: Deserializer<'de>,
{
    let value = serde_yaml::Value::deserialize(deserializer)?;
    let text = match value {
        serde_yaml::Value::String(s) => s,
        serde_yaml::Value::Sequence(items) => items
            .into_iter()
            .map(|v| match v {
                serde_yaml::Value::String(s) => s,
                other => serde_yaml::to_string(&other)
                    .unwrap_or_default()
                    .trim()
                    .to_string(),
            })
            .filter(|s| !s.is_empty())
            .collect::<Vec<_>>()
            .join("；"),
        serde_yaml::Value::Null => String::new(),
        other => serde_yaml::to_string(&other)
            .unwrap_or_default()
            .trim()
            .to_string(),
    };
    Ok(text)
}

pub fn novel_root(slug: &str) -> PathBuf {
    paths::novels_root().join(slug)
}

pub fn list_novel_slugs() -> anyhow::Result<Vec<String>> {
    let root = paths::novels_root();
    if !root.exists() {
        fs::create_dir_all(&root)?;
        return Ok(vec![]);
    }
    let mut slugs = Vec::new();
    for entry in fs::read_dir(&root)? {
        let entry = entry?;
        if entry.file_type()?.is_dir() {
            if let Some(name) = entry.file_name().to_str() {
                if name.starts_with('.') {
                    continue;
                }
                slugs.push(name.to_string());
            }
        }
    }
    slugs.sort();
    Ok(slugs)
}

pub fn create_novel(slug: &str, title: &str) -> anyhow::Result<()> {
    let root = novel_root(slug);
    if root.exists() {
        anyhow::bail!("novel already exists: {}", slug);
    }
    let dirs = [
        "bible/characters",
        "outline",
        "scenes",
        "drafts",
        "reviews",
        "exports",
    ];
    for d in dirs {
        fs::create_dir_all(root.join(d))?;
    }
    let meta = format!(
        r#"title: "{title}"
slug: "{slug}"
genre: ""
pov: "第三人称有限"
tone: ""
target_chapters: 30
words_per_chapter: 3000
language: zh-CN
phase: ideation
"#
    );
    fs::write(root.join("meta.yaml"), meta)?;
    fs::write(
        root.join("outline").join("chapters.yaml"),
        "chapters: []\n",
    )?;
    fs::write(root.join("story-so-far.md"), "# 剧情摘要\n\n")?;
    Ok(())
}

pub fn get_meta(slug: &str) -> anyhow::Result<NovelMeta> {
    let path = novel_root(slug).join("meta.yaml");
    let text = fs::read_to_string(&path)?;
    let mut meta: NovelMeta = serde_yaml::from_str(&text)?;
    if meta.guide_id.is_none() {
        meta.guide_id = read_guide_id_file(slug);
    }
    Ok(meta)
}

pub fn list_novel_summaries() -> anyhow::Result<Vec<NovelSummary>> {
    let mut out = Vec::new();
    for slug in list_novel_slugs()? {
        if let Ok(meta) = get_meta(&slug) {
            out.push(NovelSummary {
                slug: meta.slug.clone(),
                title: meta.title.clone(),
                phase: meta.phase.clone(),
                genre: meta.genre.clone(),
                guide_id: meta.guide_id.clone(),
            });
        }
    }
    Ok(out)
}

pub fn read_guide_id_file(slug: &str) -> Option<String> {
    let path = novel_root(slug).join("intake").join("guide.yaml");
    let text = fs::read_to_string(path).ok()?;
    for line in text.lines() {
        let line = line.trim();
        if let Some(rest) = line.strip_prefix("guide_id:") {
            let id = rest.trim().trim_matches('"').to_string();
            if !id.is_empty() {
                return Some(id);
            }
        }
    }
    None
}

pub fn set_phase(slug: &str, phase: &str) -> anyhow::Result<NovelMeta> {
    let mut meta = get_meta(slug)?;
    meta.phase = phase.to_string();
    save_meta(slug, &meta)?;
    Ok(meta)
}

pub fn save_meta(slug: &str, meta: &NovelMeta) -> anyhow::Result<()> {
    let path = novel_root(slug).join("meta.yaml");
    let text = serde_yaml::to_string(meta)?;
    fs::write(path, text)?;
    Ok(())
}

pub fn list_chapters(slug: &str) -> anyhow::Result<Vec<ChapterEntry>> {
    let path = novel_root(slug).join("outline").join("chapters.yaml");
    if !path.exists() {
        return Ok(vec![]);
    }
    let text = fs::read_to_string(&path)?;
    parse_chapters_file(&text)
}

/// 解析章表 YAML，允许空列表（大纲/设定阶段尚未划分章节）
fn parse_chapters_file(text: &str) -> anyhow::Result<Vec<ChapterEntry>> {
    let file: ChaptersFile =
        serde_yaml::from_str(text).map_err(|e| anyhow::anyhow!("章表 YAML 无效: {e}"))?;
    Ok(file.chapters)
}

pub fn parse_chapters_yaml(text: &str) -> anyhow::Result<Vec<ChapterEntry>> {
    let chapters = parse_chapters_file(text)?;
    if chapters.is_empty() {
        anyhow::bail!("章表至少需要一章");
    }
    for ch in &chapters {
        if ch.id.trim().is_empty() {
            anyhow::bail!("存在空的章节 id");
        }
    }
    Ok(chapters)
}

pub fn save_chapters_yaml(slug: &str, raw: &str) -> anyhow::Result<Vec<ChapterEntry>> {
    let chapters = parse_chapters_yaml(raw)?;
    write_text_file(slug, "outline/chapters.yaml", raw)?;
    Ok(chapters)
}

pub fn update_chapter_status(slug: &str, chapter_id: &str, status: &str) -> anyhow::Result<()> {
    let path = novel_root(slug).join("outline").join("chapters.yaml");
    if !path.exists() {
        return Ok(());
    }
    let text = fs::read_to_string(&path)?;
    let mut chapters = parse_chapters_file(&text)?;
    if chapters.is_empty() {
        return Ok(());
    }
    let mut found = false;
    for ch in &mut chapters {
        if ch.id == chapter_id {
            ch.status = status.to_string();
            found = true;
            break;
        }
    }
    if !found {
        return Ok(());
    }
    let out = serde_yaml::to_string(&ChaptersFile { chapters })?;
    fs::write(path, out)?;
    Ok(())
}

pub fn update_chapter_meta(
    slug: &str,
    chapter_id: &str,
    title: Option<&str>,
    premise: Option<&str>,
) -> anyhow::Result<()> {
    let path = novel_root(slug).join("outline").join("chapters.yaml");
    if !path.exists() {
        anyhow::bail!("尚无章节划分文件");
    }
    let text = fs::read_to_string(&path)?;
    let mut chapters = parse_chapters_file(&text)?;
    if chapters.is_empty() {
        anyhow::bail!("章表为空");
    }
    let mut found = false;
    for ch in &mut chapters {
        if ch.id == chapter_id {
            if let Some(t) = title {
                let t = t.trim();
                if !t.is_empty() {
                    ch.title = t.to_string();
                }
            }
            if let Some(p) = premise {
                let p = p.trim();
                if !p.is_empty() {
                    ch.premise = p.to_string();
                }
            }
            found = true;
            break;
        }
    }
    if !found {
        anyhow::bail!("未找到章节: {}", chapter_id);
    }
    let out = serde_yaml::to_string(&ChaptersFile { chapters })?;
    fs::write(path, out)?;
    Ok(())
}

pub fn list_chapter_drafts(slug: &str) -> anyhow::Result<Vec<DraftFileEntry>> {
    let drafts_root = novel_root(slug).join("drafts");
    if !drafts_root.exists() {
        return Ok(vec![]);
    }
    let mut out = Vec::new();
    for ch_dir in fs::read_dir(&drafts_root)? {
        let ch_dir = ch_dir?;
        if !ch_dir.file_type()?.is_dir() {
            continue;
        }
        let chapter_id = ch_dir.file_name().to_string_lossy().to_string();
        for file in fs::read_dir(ch_dir.path())? {
            let file = file?;
            let name = file.file_name().to_string_lossy().to_string();
            if let Some(rest) = name.strip_prefix('v').and_then(|s| s.strip_suffix(".md")) {
                if let Ok(version) = rest.parse::<u32>() {
                    out.push(DraftFileEntry {
                        chapter_id: chapter_id.clone(),
                        filename: name,
                        version,
                    });
                }
            }
        }
    }
    out.sort_by(|a, b| {
        a.chapter_id
            .cmp(&b.chapter_id)
            .then(a.version.cmp(&b.version))
    });
    Ok(out)
}

pub fn list_chapter_versions(slug: &str, chapter_id: &str) -> anyhow::Result<Vec<DraftFileEntry>> {
    let dir = novel_root(slug).join("drafts").join(chapter_id);
    if !dir.exists() {
        return Ok(vec![]);
    }
    let mut out = Vec::new();
    for file in fs::read_dir(&dir)? {
        let file = file?;
        if !file.file_type()?.is_file() {
            continue;
        }
        let name = file.file_name().to_string_lossy().to_string();
        if let Some(rest) = name.strip_prefix('v').and_then(|s| s.strip_suffix(".md")) {
            if let Ok(version) = rest.parse::<u32>() {
                out.push(DraftFileEntry {
                    chapter_id: chapter_id.to_string(),
                    filename: name,
                    version,
                });
            }
        }
    }
    out.sort_by(|a, b| a.version.cmp(&b.version));
    Ok(out)
}

pub fn read_chapter_version(slug: &str, chapter_id: &str, version: u32) -> anyhow::Result<String> {
    if version == 0 {
        anyhow::bail!("version 必须 >= 1");
    }
    let rel = format!("drafts/{chapter_id}/v{version}.md");
    let path = novel_root(slug).join(&rel);
    if !path.exists() {
        anyhow::bail!("未找到稿本版本: {chapter_id}/v{version}.md");
    }
    read_text_file(slug, &rel)
}

pub fn delete_chapter_version(slug: &str, chapter_id: &str, version: u32) -> anyhow::Result<()> {
    if version == 0 {
        anyhow::bail!("version 必须 >= 1");
    }
    let rel = format!("drafts/{chapter_id}/v{version}.md");
    let path = novel_root(slug).join(&rel);
    if !path.exists() {
        anyhow::bail!("未找到稿本版本: {chapter_id}/v{version}.md");
    }
    fs::remove_file(path)?;
    let still_has = !list_chapter_versions(slug, chapter_id)?.is_empty();
    if !still_has {
        let _ = update_chapter_status(slug, chapter_id, "planned");
    }
    Ok(())
}

pub fn snapshot_latest_drafts_as_v1(slug: &str) -> anyhow::Result<()> {
    let chapters = list_chapters(slug)?;
    for ch in chapters {
        let dir = novel_root(slug).join("drafts").join(&ch.id);
        if !dir.exists() {
            continue;
        }
        let v1_path = dir.join("v1.md");
        if v1_path.exists() {
            continue;
        }
        if let Some((_, latest_path)) = latest_draft_file(slug, &ch.id)? {
            let content = fs::read_to_string(latest_path)?;
            fs::write(v1_path, content)?;
        }
    }
    Ok(())
}

pub fn read_text_file(slug: &str, relative: &str) -> anyhow::Result<String> {
    let path = novel_root(slug).join(relative);
    if !path.exists() {
        return Ok(String::new());
    }
    Ok(fs::read_to_string(path)?)
}

pub fn write_text_file(slug: &str, relative: &str, content: &str) -> anyhow::Result<()> {
    let path = novel_root(slug).join(relative);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(path, content)?;
    Ok(())
}

/// 写入草稿新版本 `drafts/{chapter_id}/vN.md`
pub fn write_draft(slug: &str, chapter_id: &str, content: &str) -> anyhow::Result<String> {
    let dir = novel_root(slug).join("drafts").join(chapter_id);
    fs::create_dir_all(&dir)?;
    let next = next_draft_version(&dir)?;
    let filename = format!("v{next}.md");
    let body = format!(
        "---\nchapter_id: {chapter_id}\nversion: {next}\n---\n\n{content}"
    );
    fs::write(dir.join(&filename), body)?;
    let _ = update_chapter_status(slug, chapter_id, "drafting");
    Ok(filename)
}

/// 若该章已有草稿，则重写最新版本；否则写入新版本。
pub fn rewrite_or_write_draft(slug: &str, chapter_id: &str, content: &str) -> anyhow::Result<(String, bool)> {
    let dir = novel_root(slug).join("drafts").join(chapter_id);
    fs::create_dir_all(&dir)?;

    let mut latest: Option<(u32, PathBuf)> = None;
    for entry in fs::read_dir(&dir)? {
        let path = entry?.path();
        let Some(name_os) = path.file_name() else {
            continue;
        };
        let name = name_os.to_string_lossy();
        if let Some(rest) = name.strip_prefix('v').and_then(|s| s.strip_suffix(".md")) {
            if let Ok(n) = rest.parse::<u32>() {
                if latest.as_ref().map(|(v, _)| n > *v).unwrap_or(true) {
                    latest = Some((n, path.clone()));
                }
            }
        }
    }

    if let Some((ver, path)) = latest {
        let body = format!(
            "---\nchapter_id: {chapter_id}\nversion: {ver}\n---\n\n{content}"
        );
        fs::write(&path, body)?;
        let _ = update_chapter_status(slug, chapter_id, "drafting");
        let filename = path
            .file_name()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_else(|| format!("v{ver}.md"));
        return Ok((filename, true));
    }

    let filename = write_draft(slug, chapter_id, content)?;
    Ok((filename, false))
}

fn next_draft_version(dir: &Path) -> anyhow::Result<u32> {
    let mut max_v = 0u32;
    if dir.exists() {
        for entry in fs::read_dir(dir)? {
            let name = entry?.file_name();
            let name = name.to_string_lossy();
            if let Some(rest) = name.strip_prefix('v').and_then(|s| s.strip_suffix(".md")) {
                if let Ok(n) = rest.parse::<u32>() {
                    max_v = max_v.max(n);
                }
            }
        }
    }
    Ok(max_v + 1)
}

pub fn read_chapter_preview(slug: &str, chapter_id: &str) -> anyhow::Result<String> {
    let final_rel = format!("drafts/{chapter_id}/final.md");
    if novel_root(slug).join(&final_rel).exists() {
        return read_text_file(slug, &final_rel);
    }
    Ok(latest_draft(slug, chapter_id)?.unwrap_or_default())
}

pub fn chapter_has_content(slug: &str, chapter_id: &str) -> anyhow::Result<bool> {
    let final_rel = format!("drafts/{chapter_id}/final.md");
    if novel_root(slug).join(&final_rel).exists() {
        let text = read_text_file(slug, &final_rel)?;
        return Ok(!strip_md_frontmatter(&text).trim().is_empty());
    }
    if let Some(draft) = latest_draft(slug, chapter_id)? {
        return Ok(!strip_md_frontmatter(&draft).trim().is_empty());
    }
    Ok(false)
}

pub fn latest_draft(slug: &str, chapter_id: &str) -> anyhow::Result<Option<String>> {
    Ok(latest_draft_file(slug, chapter_id)?
        .map(|(_, p)| fs::read_to_string(p))
        .transpose()?)
}

fn latest_draft_file(slug: &str, chapter_id: &str) -> anyhow::Result<Option<(u32, PathBuf)>> {
    let dir = novel_root(slug).join("drafts").join(chapter_id);
    if !dir.exists() {
        return Ok(None);
    }
    let mut best: Option<(u32, PathBuf)> = None;
    for entry in fs::read_dir(&dir)? {
        let path = entry?.path();
        let name = path.file_name().unwrap().to_string_lossy();
        if let Some(rest) = name.strip_prefix('v').and_then(|s| s.strip_suffix(".md")) {
            if let Ok(n) = rest.parse::<u32>() {
                if best.as_ref().map(|(v, _)| n > *v).unwrap_or(true) {
                    best = Some((n, path));
                }
            }
        }
    }
    Ok(best)
}

pub fn export_full(slug: &str) -> anyhow::Result<String> {
    let chapters = list_chapters(slug)?;
    let meta = get_meta(slug)?;
    let mut out = format!("# {}\n\n", meta.title);
    for ch in chapters {
        out.push_str(&format!("\n## {} {}\n\n", ch.id, ch.title));
        let final_path = format!("drafts/{}/final.md", ch.id);
        let text = if novel_root(slug).join(&final_path).exists() {
            read_text_file(slug, &final_path)?
        } else if let Some(draft) = latest_draft(slug, &ch.id)? {
            draft
        } else {
            continue;
        };
        out.push_str(&strip_md_frontmatter(&text));
        out.push('\n');
    }
    let export_path = novel_root(slug).join("exports").join("full.md");
    if let Some(parent) = export_path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(&export_path, &out)?;
    Ok(out)
}

fn strip_md_frontmatter(raw: &str) -> String {
    if raw.starts_with("---") {
        if let Some(end) = raw[3..].find("---") {
            return raw[3 + end + 3..].trim_start().to_string();
        }
    }
    raw.to_string()
}

pub fn delete_novel(slug: &str) -> anyhow::Result<()> {
    let root = novel_root(slug);
    if root.exists() {
        fs::remove_dir_all(&root)?;
    }
    Ok(())
}

pub fn open_novel_folder(slug: &str) -> anyhow::Result<()> {
    let path = novel_root(slug);
    if !path.exists() {
        anyhow::bail!("项目目录不存在: {}", slug);
    }
    let path_str = path.to_string_lossy().to_string();
    #[cfg(target_os = "windows")]
    {
        std::process::Command::new("explorer")
            .arg(&path_str)
            .spawn()
            .map_err(|e| anyhow::anyhow!("无法打开文件夹: {e}"))?;
    }
    #[cfg(target_os = "macos")]
    {
        std::process::Command::new("open")
            .arg(&path_str)
            .spawn()
            .map_err(|e| anyhow::anyhow!("无法打开文件夹: {e}"))?;
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        std::process::Command::new("xdg-open")
            .arg(&path_str)
            .spawn()
            .map_err(|e| anyhow::anyhow!("无法打开文件夹: {e}"))?;
    }
    Ok(())
}

pub fn slugify(title: &str) -> String {
    let s: String = title
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() {
                c.to_ascii_lowercase()
            } else if c.is_whitespace() || c == '-' || c == '_' {
                '-'
            } else {
                '-'
            }
        })
        .collect();
    let s = s.split('-').filter(|p| !p.is_empty()).collect::<Vec<_>>().join("-");
    if s.is_empty() {
        "novel".to_string()
    } else {
        s.chars().take(48).collect()
    }
}
