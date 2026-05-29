use serde::{Deserialize, Serialize};
use std::fs;

use crate::project;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContinuityIssue {
    pub severity: String,
    pub category: String,
    pub location: String,
    pub description: String,
    pub suggestion: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContinuityReview {
    pub chapter_id: String,
    pub draft_version: String,
    pub passed: bool,
    pub issues: Vec<ContinuityIssue>,
    pub summary: String,
}

pub fn review_path(slug: &str, chapter_id: &str) -> std::path::PathBuf {
    project::novel_root(slug)
        .join("reviews")
        .join(format!("{chapter_id}-continuity.json"))
}

pub fn load_review(slug: &str, chapter_id: &str) -> anyhow::Result<Option<ContinuityReview>> {
    let path = review_path(slug, chapter_id);
    if !path.exists() {
        return Ok(None);
    }
    let text = fs::read_to_string(path)?;
    Ok(Some(serde_json::from_str(&text)?))
}

pub fn save_review_from_assistant(
    slug: &str,
    chapter_id: &str,
    assistant_text: &str,
) -> anyhow::Result<ContinuityReview> {
    let json = extract_json_block(assistant_text);
    let mut review: ContinuityReview = serde_json::from_str(json)?;
    review.chapter_id = chapter_id.to_string();
    if review.draft_version.is_empty() {
        review.draft_version = latest_draft_filename(slug, chapter_id)?;
    }
    review.passed = !review
        .issues
        .iter()
        .any(|i| i.severity.eq_ignore_ascii_case("error"));

    let path = review_path(slug, chapter_id);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(path, serde_json::to_string_pretty(&review)?)?;
    Ok(review)
}

fn latest_draft_filename(slug: &str, chapter_id: &str) -> anyhow::Result<String> {
    let dir = project::novel_root(slug).join("drafts").join(chapter_id);
    if !dir.exists() {
        return Ok("v1.md".to_string());
    }
    let mut best = 0u32;
    for entry in fs::read_dir(&dir)? {
        let name = entry?.file_name().to_string_lossy().to_string();
        if let Some(rest) = name.strip_prefix('v').and_then(|s| s.strip_suffix(".md")) {
            if let Ok(n) = rest.parse::<u32>() {
                best = best.max(n);
            }
        }
    }
    Ok(if best == 0 {
        "v1.md".to_string()
    } else {
        format!("v{best}.md")
    })
}

fn extract_json_block(text: &str) -> &str {
    let trimmed = text.trim();
    if let Some(start) = trimmed.find('{') {
        if let Some(end) = trimmed.rfind('}') {
            return &trimmed[start..=end];
        }
    }
    trimmed
}
