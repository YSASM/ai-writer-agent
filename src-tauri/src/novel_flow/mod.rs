use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

use crate::continuity;
use crate::guides;
use crate::intake::{self, IntakeConfirmed};
use crate::llm::{self, ChatMessage};
use crate::project;
use crate::prompt;
use crate::workflow;

/// 流式标记：通知前端大纲编写结束、进入章节生成阶段。
pub const PHASE_MARK_CHAPTERS: &str = "\u{241E}__PHASE_CHAPTERS__\u{241E}";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkflowTurn {
    pub role: String,
    pub content: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct WorkflowSession {
    pub sub_step: String,
    pub history: Vec<WorkflowTurn>,
    #[serde(default)]
    pub selected_title: String,
    /// 最近一次 AI 返回的可点选候选（刷新页面后恢复）
    #[serde(default)]
    pub last_options: Vec<String>,
    #[serde(default)]
    pub title_skipped: bool,
    #[serde(default)]
    pub pitch_skipped: bool,
    #[serde(default)]
    pub confirmed_pitch: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkflowChatResponse {
    pub message: String,
    #[serde(default)]
    pub options: Vec<String>,
    pub sub_step: String,
    #[serde(default)]
    pub artifact: Option<String>,
    #[serde(default)]
    pub chapters_artifact: Option<String>,
    pub session: WorkflowSession,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct TaskState {
    pub status: String,
    #[serde(default)]
    pub current_chapter_id: Option<String>,
    pub total_chapters: u32,
    pub drafted_count: u32,
    pub pending_count: u32,
    #[serde(default)]
    pub queue_len: u32,
    #[serde(default)]
    pub last_message: String,
}

fn task_state_path(slug: &str) -> PathBuf {
    project::novel_root(slug).join("workflow").join("task-state.json")
}

pub fn get_task_state(slug: &str) -> TaskState {
    let path = task_state_path(slug);
    if !path.exists() {
        return refresh_task_state(slug, "idle", None, "");
    }
    let text = fs::read_to_string(&path).unwrap_or_default();
    serde_json::from_str(&text).unwrap_or_else(|_| TaskState::default())
}

pub fn refresh_task_state(
    slug: &str,
    status: &str,
    current_chapter_id: Option<String>,
    last_message: &str,
) -> TaskState {
    let chapters = project::list_chapters(slug).unwrap_or_default();
    let total = chapters.len() as u32;
    let drafted = chapters
        .iter()
        .filter(|c| c.status != "planned")
        .count() as u32;
    let pending = chapters
        .iter()
        .filter(|c| c.status == "planned" || c.status == "drafting")
        .count() as u32;
    let state = TaskState {
        status: status.to_string(),
        current_chapter_id,
        total_chapters: total,
        drafted_count: drafted,
        pending_count: pending,
        queue_len: 0,
        last_message: last_message.to_string(),
    };
    if let Some(parent) = task_state_path(slug).parent() {
        let _ = fs::create_dir_all(parent);
    }
    let _ = fs::write(
        task_state_path(slug),
        serde_json::to_string_pretty(&state).unwrap_or_default(),
    );
    state
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AutoDraftResult {
    pub chapter_id: String,
    pub chapter_title: String,
    pub filename: String,
    pub content_preview: String,
    pub done: bool,
    pub message: String,
}

fn upsert_story_so_far(slug: &str, chapter_id: &str, chapter_title: &str, summary: &str) -> anyhow::Result<()> {
    let section = format!("## {} {}\n\n{}\n", chapter_id, chapter_title, summary.trim());
    let old = project::read_text_file(slug, "story-so-far.md").unwrap_or_default();
    let marker = format!("## {} ", chapter_id);
    if let Some(start) = old.find(&marker) {
        let rest = &old[start + marker.len()..];
        let next_rel = rest.find("\n## ").map(|i| start + marker.len() + i + 1);
        let mut merged = String::new();
        merged.push_str(&old[..start]);
        merged.push_str(&section);
        if let Some(next) = next_rel {
            merged.push_str(&old[next..]);
        }
        project::write_text_file(slug, "story-so-far.md", merged.trim_end())?;
        return Ok(());
    }
    let mut merged = old.trim_end().to_string();
    if !merged.is_empty() {
        merged.push_str("\n\n");
    } else {
        merged.push_str("# 剧情摘要\n\n");
    }
    merged.push_str(&section);
    project::write_text_file(slug, "story-so-far.md", merged.trim_end())?;
    Ok(())
}

async fn auto_summary_and_review(
    cfg: &crate::config::LlmConfig,
    slug: &str,
    ch: &project::ChapterEntry,
    chapter_body: &str,
) -> anyhow::Result<(String, continuity::ContinuityReview)> {
    let summary_system = prompt::build_system_prompt("novel-editor", Some(slug))?;
    let (sum_profile, sum_provider) = crate::config::resolve_profile(cfg, "novel-editor")?;
    let summary_user = format!(
        "请为章节 {} {} 生成 120-240 字中文摘要，聚焦关键事件、人物关系变化、伏笔与未解问题。\
         只输出摘要正文，不要标题。\n\n章节正文：\n{}",
        ch.id,
        ch.title,
        chapter_body.chars().take(14000).collect::<String>()
    );
    let summary_res = llm::chat_for_profile(
        cfg,
        sum_profile,
        sum_provider,
        vec![
            ChatMessage {
                role: "system".to_string(),
                content: summary_system,
            },
            ChatMessage {
                role: "user".to_string(),
                content: summary_user,
            },
        ],
    )
    .await?;
    let summary = summary_res.content.trim().to_string();
    project::write_text_file(
        slug,
        &format!("reviews/{}-summary.md", ch.id),
        &format!("# {} {}\n\n{}\n", ch.id, ch.title, summary),
    )?;
    upsert_story_so_far(slug, &ch.id, &ch.title, &summary)?;

    let outline = project::read_text_file(slug, "outline/acts.md").unwrap_or_default();
    let review_system = prompt::build_system_prompt("novel-continuity", Some(slug))?;
    let (rev_profile, rev_provider) = crate::config::resolve_profile(cfg, "novel-continuity")?;
    let review_user = format!(
        "请按 continuity JSON schema 输出审校结果，禁止输出 JSON 以外文字。\n\
         chapter_id 用 {}；draft_version 可留空。\n\
         结合本章摘要、本章正文与大纲判断一致性。\n\n\
         本章摘要：\n{}\n\n\
         本章正文摘录：\n{}\n\n\
         全书大纲摘录：\n{}",
        ch.id,
        summary,
        chapter_body.chars().take(12000).collect::<String>(),
        outline.chars().take(6000).collect::<String>()
    );
    let review_res = llm::chat_for_profile(
        cfg,
        rev_profile,
        rev_provider,
        vec![
            ChatMessage {
                role: "system".to_string(),
                content: review_system,
            },
            ChatMessage {
                role: "user".to_string(),
                content: review_user,
            },
        ],
    )
    .await?;
    let review = continuity::save_review_from_assistant(slug, &ch.id, &review_res.content)?;
    let _ = project::update_chapter_status(slug, &ch.id, "reviewed");
    Ok((summary, review))
}

fn session_path(slug: &str, step: &str) -> PathBuf {
    project::novel_root(slug)
        .join("workflow")
        .join(format!("chat-{step}.json"))
}

pub fn load_session(slug: &str, step: &str, default_sub: &str) -> WorkflowSession {
    let path = session_path(slug, step);
    if !path.exists() {
        return WorkflowSession {
            sub_step: default_sub.to_string(),
            ..Default::default()
        };
    }
    let text = fs::read_to_string(&path).unwrap_or_default();
    serde_json::from_str(&text).unwrap_or_else(|_| WorkflowSession {
        sub_step: default_sub.to_string(),
        ..Default::default()
    })
}

pub fn save_session(slug: &str, step: &str, session: &WorkflowSession) -> anyhow::Result<()> {
    let path = session_path(slug, step);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let json = serde_json::to_string_pretty(session)?;
    fs::write(path, json)?;
    Ok(())
}

/// 根据第一阶段已敲定的书名/简介，预置第二阶段会话（跳过对应子步骤）
pub fn seed_title_pitch_session(slug: &str, confirmed: &IntakeConfirmed) -> anyhow::Result<()> {
    if !confirmed.title_confirmed && !confirmed.pitch_confirmed {
        return Ok(());
    }
    let mut session = load_session(slug, "title_pitch", "titles");
    if !session.history.is_empty() {
        return Ok(());
    }

    if confirmed.title_confirmed {
        session.selected_title = confirmed.confirmed_title.clone();
        session.title_skipped = true;
        if confirmed.pitch_confirmed {
            session.pitch_skipped = true;
            session.confirmed_pitch = confirmed.confirmed_pitch.clone();
            session.sub_step = "complete".to_string();
            session.history.push(WorkflowTurn {
                role: "引路人".to_string(),
                content: format!(
                    "设定阶段你已经定好书名《{}》和简介。确认无误就可以干杯，进入大纲。",
                    confirmed.confirmed_title
                ),
            });
        } else {
            session.sub_step = "pitch".to_string();
            session.history.push(WorkflowTurn {
                role: "引路人".to_string(),
                content: format!(
                    "设定阶段你已经定下书名《{}》。我们跳过书名，直接来挑简介。",
                    confirmed.confirmed_title
                ),
            });
        }
    } else if confirmed.pitch_confirmed {
        session.pitch_skipped = true;
        session.confirmed_pitch = confirmed.confirmed_pitch.clone();
        session.sub_step = "titles".to_string();
        session.history.push(WorkflowTurn {
            role: "引路人".to_string(),
            content: "设定阶段你已经写好了简介。接下来挑一个书名，或自己输入。".to_string(),
        });
    }

    save_session(slug, "title_pitch", &session)
}

pub fn ensure_title_pitch_session(slug: &str) -> anyhow::Result<WorkflowSession> {
    let confirmed = intake::load_or_detect_intake_confirmed(slug)?;
    seed_title_pitch_session(slug, &confirmed)?;
    Ok(load_session(slug, "title_pitch", "titles"))
}

fn format_history(history: &[WorkflowTurn]) -> String {
    history
        .iter()
        .map(|t| format!("【{}】\n{}", t.role, t.content))
        .collect::<Vec<_>>()
        .join("\n\n")
}

fn intake_context_for_workflow(slug: &str) -> String {
    let mut parts = Vec::new();
    if let Ok(conv) = project::read_text_file(slug, "intake/conversation.md") {
        if !conv.trim().is_empty() {
            let excerpt: String = conv.chars().take(8000).collect();
            parts.push(format!("## 第一阶段对话摘录\n{excerpt}"));
        }
    }
    if let Ok(pitch) = project::read_text_file(slug, "intake/pitch.md") {
        if !pitch.trim().is_empty() {
            parts.push(format!("## 暂定简介\n{pitch}"));
        }
    }
    if let Ok(notes) = project::read_text_file(slug, "intake/story-notes.md") {
        if !notes.trim().is_empty() {
            let excerpt: String = notes.chars().take(2000).collect();
            parts.push(format!("## 创作要点\n{excerpt}"));
        }
    }
    if let Ok(world) = project::read_text_file(slug, "bible/world.md") {
        if !world.trim().is_empty() {
            let excerpt: String = world.chars().take(2500).collect();
            parts.push(format!("## 世界观\n{excerpt}"));
        }
    }
    if let Ok(chars) = project::read_text_file(slug, "bible/characters/main.md") {
        if !chars.trim().is_empty() {
            let excerpt: String = chars.chars().take(2000).collect();
            parts.push(format!("## 主要人物\n{excerpt}"));
        }
    }
    parts.join("\n\n")
}

fn workflow_output_rules(step: &str) -> &'static str {
    match step {
        "title_pitch" => "\
## 第二阶段输出格式（覆盖 novel-intake 中 question 格式）

本阶段**禁止**输出 `{\"question\":\"…\"}`。必须只输出一个 JSON 对象，字段：
- `message`：给作者看的短说明（1–3 句，引路人口吻）
- `options`：字符串数组，**必填且不可为空**
- `sub_step`：`titles` 或 `pitch`

不要 markdown 代码围栏，不要 JSON 外的任何文字。",
        "outline" | "structure" => "\
## 工作流输出格式

只输出一个 JSON 对象：`message`、`options`（可为空数组）、`sub_step`、`artifact`。
在 `outline` 步骤中，`artifact` 是大纲正文（Markdown），**不要输出 chapters_artifact 或章表**，
章节会在确认后由系统单独分批生成，避免单次输出过长被截断。
不要 markdown 代码围栏，不要 JSON 外的任何文字。",
        _ => "\
只输出单个 JSON 对象，不要 markdown 代码围栏。",
    }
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

fn workflow_system(slug: &str, step: &str) -> anyhow::Result<String> {
    let skill_id = match step {
        "title_pitch" => "novel-intake",
        "outline" | "structure" => "novel-architect",
        _ => "novel-intake",
    };
    let base = prompt::build_system_prompt(skill_id, Some(slug))?;
    let meta = project::get_meta(slug)?;
    let guide_id = meta.guide_id.as_deref().unwrap_or("tako-oracle");
    let persona = guides::build_intake_system(guide_id)?;
    Ok(format!(
        "{base}\n\n---\n\n## 引导者口吻（本阶段对话用此人设回复 message）\n\n{persona}\n\n\
         {rules}\n\n\
         硬性要求：assistant 侧最终输出必须是**单个 JSON 对象**，不要 markdown 代码围栏外的文字。",
        rules = workflow_output_rules(step),
    ))
}

fn step_instruction(
    step: &str,
    sub_step: &str,
    selected_title: &str,
    target_chapters: usize,
) -> String {
    match (step, sub_step) {
        ("title_pitch", "titles") => {
            "任务：根据上方设定与对话，给出 4–6 个**不同风格**的书名候选。\n\
             - options 必须是 4–6 个短书名（每项 ≤20 字），不可为空\n\
             - message 用引路人口吻简短说明这些名字的韵味（1–3 句）\n\
             - sub_step 固定为 \"titles\"\n\
             示例：{\"message\":\"这几个名字分别偏轻松、克系和反差感，你点一个顺眼的。\",\"options\":[\"书名甲\",\"书名乙\",\"书名丙\",\"书名丁\"],\"sub_step\":\"titles\"}"
                .to_string()
        }
        ("title_pitch", "pitch") => {
            let title = if selected_title.trim().is_empty() {
                "未命名"
            } else {
                selected_title.trim()
            };
            format!(
                "用户已选书名：《{title}》。\n\
                 任务：只围绕这个书名提供 3–4 段简介候选（options，每段 2–5 句）。\n\
                 严禁使用其他书名或替换成旧标题。sub_step 固定为 \"pitch\"。\n\
                 示例：{{\"message\":\"按不同侧重点写了四版简介，点选或继续改。\",\"options\":[\"简介段落一…\",\"简介段落二…\"],\"sub_step\":\"pitch\"}}"
            )
        }
        ("outline", _) => {
            format!(
                "写全书大纲到 artifact（Markdown）。必须包含：核心设定、主线与关键转折、\
                 以及清晰的分卷结构——逐卷给出卷名和该卷涵盖的剧情阶段，整体卷章规模要能支撑约 {target_chapters} 章。\
                 **不要输出 chapters_artifact 或章表**，章节会在确认后由系统按分卷分批生成。\
                 只输出 JSON：{{\"message\":\"…\",\"options\":[],\"sub_step\":\"outline\",\"artifact\":\"# 大纲\\n## 第一卷 …\\n…\"}}"
            )
        }
        ("structure", _) => {
            "划分卷与章。artifact 为完整 chapters.yaml（每项含 id, title, volume, pov, premise, status；volume 可空）。JSON：{\"message\",\"options\":[],\"sub_step\":\"structure\",\"artifact\":\"chapters:\\n  - id: ch01\\n    title: …\\n    volume: 第一卷\\n    pov: …\\n    premise: …\\n    status: planned\\n\"}"
                .to_string()
        }
        _ => "只输出 JSON：{\"message\":\"\",\"options\":[],\"sub_step\":\"\"}".to_string(),
    }
}

fn apply_artifact(
    slug: &str,
    step: &str,
    art: &str,
    chapters_artifact: Option<&str>,
) -> anyhow::Result<()> {
    match step {
        "outline" => {
            if !art.trim().is_empty() {
                project::write_text_file(slug, "outline/acts.md", art)?;
            }
            if let Some(ch_art) = chapters_artifact {
                if !ch_art.trim().is_empty() {
                    project::save_chapters_yaml(slug, ch_art)?;
                }
            }
        }
        "structure" => {
            if !art.trim().is_empty() {
                project::save_chapters_yaml(slug, art)?;
            }
        }
        _ => {}
    }
    Ok(())
}

#[derive(Debug, Deserialize)]
struct RawWorkflowLlm {
    message: Option<String>,
    question: Option<String>,
    #[serde(default)]
    options: Vec<String>,
    #[serde(default)]
    sub_step: String,
    artifact: Option<String>,
    chapters_artifact: Option<String>,
}

fn parse_workflow_llm(text: &str, default_sub_step: &str) -> anyhow::Result<WorkflowChatResponse> {
    let block = extract_json_block(text);
    let raw: RawWorkflowLlm = serde_json::from_str(block)
        .map_err(|e| anyhow::anyhow!("无法解析工作流 JSON: {e}\n原文摘录: {}", block.chars().take(400).collect::<String>()))?;
    let message = raw
        .message
        .or(raw.question)
        .unwrap_or_default()
        .trim()
        .to_string();
    let sub_step = if raw.sub_step.is_empty() {
        default_sub_step.to_string()
    } else {
        raw.sub_step
    };
    Ok(WorkflowChatResponse {
        message,
        options: raw.options,
        sub_step,
        artifact: raw.artifact,
        chapters_artifact: raw.chapters_artifact,
        session: WorkflowSession::default(),
    })
}

async fn llm_workflow_round<F>(
    cfg: &crate::config::LlmConfig,
    profile: &crate::config::Profile,
    provider: &crate::config::Provider,
    messages: Vec<ChatMessage>,
    cancel: Option<&std::sync::atomic::AtomicBool>,
    stream: bool,
    mut on_chunk: F,
) -> anyhow::Result<String>
where
    F: FnMut(&str),
{
    let res = if stream {
        llm::chat_stream_for_profile(cfg, profile, provider, messages, cancel, |c| {
            on_chunk(c);
        })
        .await?
    } else {
        llm::chat_for_profile(cfg, profile, provider, messages).await?
    };
    Ok(res.content)
}

fn fallback_title_options(slug: &str) -> Vec<String> {
    let Ok(meta) = project::get_meta(slug) else {
        return vec![];
    };
    let title = meta.title.trim();
    if title.is_empty() || title.contains("未命名") {
        return vec![];
    }
    vec![
        title.to_string(),
        format!("{title}（修订）"),
        format!("{title} · 别版"),
    ]
}

fn read_pitch_draft(slug: &str) -> String {
    let pitch = project::read_text_file(slug, "intake/pitch.md").unwrap_or_default();
    pitch
        .lines()
        .filter(|l| !l.starts_with('#'))
        .collect::<Vec<_>>()
        .join("\n")
        .trim()
        .to_string()
}

fn fallback_pitch_options(slug: &str) -> Vec<String> {
    let draft = read_pitch_draft(slug);
    if draft.len() < 20 {
        return vec![];
    }
    vec![draft]
}

/// 大纲阶段上下文：强制注入已确认的书名与简介，避免模型另起书名。
fn outline_context(slug: &str, meta: &project::NovelMeta) -> String {
    let mut parts = Vec::new();
    let title = meta.title.trim();
    if !title.is_empty() && !title.contains("未命名") {
        parts.push(format!(
            "本书书名：《{title}》。大纲与章节标题必须沿用此书名设定，禁止另起或改写书名。"
        ));
    }
    let pitch = read_pitch_draft(slug);
    if !pitch.is_empty() {
        let excerpt: String = pitch.chars().take(1500).collect();
        parts.push(format!("## 简介\n{excerpt}"));
    }
    parts.join("\n\n")
}

#[derive(Serialize)]
struct ChaptersWrap<'a> {
    chapters: &'a [project::ChapterEntry],
}

fn serialize_chapters(chapters: &[project::ChapterEntry]) -> anyhow::Result<String> {
    Ok(serde_yaml::to_string(&ChaptersWrap { chapters })?)
}

fn strip_code_fence(s: &str) -> String {
    let t = s.trim();
    if let Some(rest) = t.strip_prefix("```") {
        let body = rest.splitn(2, '\n').nth(1).unwrap_or("");
        let body = body.strip_suffix("```").unwrap_or(body);
        return body.trim().to_string();
    }
    t.to_string()
}

#[derive(Deserialize)]
struct RawBatchChapter {
    #[serde(default)]
    id: String,
    #[serde(default)]
    title: String,
    #[serde(default)]
    volume: String,
    #[serde(default)]
    pov: String,
    #[serde(default)]
    premise: serde_yaml::Value,
    #[serde(default)]
    status: String,
}

#[derive(Deserialize)]
struct RawBatchChapters {
    #[serde(default)]
    chapters: Vec<RawBatchChapter>,
}

fn yaml_value_to_text(v: &serde_yaml::Value) -> String {
    match v {
        serde_yaml::Value::String(s) => s.clone(),
        serde_yaml::Value::Sequence(items) => items
            .iter()
            .map(yaml_value_to_text)
            .filter(|s| !s.is_empty())
            .collect::<Vec<_>>()
            .join("；"),
        serde_yaml::Value::Null => String::new(),
        other => serde_yaml::to_string(other).unwrap_or_default().trim().to_string(),
    }
}

/// 宽松解析一批章节：缺字段用默认值补齐，避免单字段缺失导致整批被丢弃。
fn parse_chapter_batch(text: &str) -> anyhow::Result<Vec<project::ChapterEntry>> {
    let stripped = strip_code_fence(text);
    let yaml = match stripped.find("chapters:") {
        Some(idx) => stripped[idx..].to_string(),
        None => stripped,
    };
    let raw: RawBatchChapters = serde_yaml::from_str(&yaml)
        .map_err(|e| anyhow::anyhow!("章节批次 YAML 解析失败: {e}"))?;
    let chapters = raw
        .chapters
        .into_iter()
        .filter(|c| !c.title.trim().is_empty() || !c.id.trim().is_empty())
        .map(|c| project::ChapterEntry {
            id: c.id.trim().to_string(),
            title: c.title.trim().to_string(),
            volume: c.volume.trim().to_string(),
            pov: {
                let p = c.pov.trim();
                if p.is_empty() { "第三人称有限".to_string() } else { p.to_string() }
            },
            premise: yaml_value_to_text(&c.premise),
            status: {
                let s = c.status.trim();
                if s.is_empty() { "planned".to_string() } else { s.to_string() }
            },
        })
        .collect();
    Ok(chapters)
}

/// 把已序号化的章表重排：ch01..chNN，保证 id 唯一、顺序正确。
fn reindex_chapters(chapters: &mut [project::ChapterEntry]) {
    let width = chapters.len().to_string().len().max(2);
    for (i, ch) in chapters.iter_mut().enumerate() {
        ch.id = format!("ch{:0width$}", i + 1, width = width);
        if ch.status.trim().is_empty() {
            ch.status = "planned".to_string();
        }
        if ch.pov.trim().is_empty() {
            ch.pov = "第三人称有限".to_string();
        }
    }
}

/// 分批续写章表，直到达到目标章数，绕开单次 max_tokens 截断。
async fn expand_chapters_to_target(
    cfg: &crate::config::LlmConfig,
    profile: &crate::config::Profile,
    provider: &crate::config::Provider,
    acts_outline: &str,
    seed_yaml: &str,
    target: usize,
) -> anyhow::Result<String> {
    const BATCH: usize = 30;
    const MAX_ROUNDS: usize = 24;
    let target = target.min(600);

    let mut chapters: Vec<project::ChapterEntry> =
        project::parse_chapters_yaml(seed_yaml).unwrap_or_default();

    let mut rounds = 0;
    while chapters.len() < target && rounds < MAX_ROUNDS {
        rounds += 1;
        let have = chapters.len();
        let want_to = (have + BATCH).min(target);
        let tail: String = chapters
            .iter()
            .rev()
            .take(8)
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .map(|c| format!("- [{}] {} {}", c.volume, c.id, c.title))
            .collect::<Vec<_>>()
            .join("\n");
        let prompt = format!(
            "你在为长篇小说续写章节列表（章表）。\n\
             目标全书共 {target} 章，目前已有 {have} 章。\n\
             请只输出第 {start} 到 {end} 章（本批 {count} 章）的 YAML，禁止重复已有章节。\n\
             必须输出 `chapters:` 列表，每项字段：id、title、volume、pov、premise(一句话)、status: planned。\n\
             volume 必须属于下方大纲中的分卷，章节顺序与剧情推进一致。\n\
             只输出 YAML，不要代码围栏，不要解释。\n\n\
             ## 全书大纲（含分卷）\n{acts}\n\n## 已有章节结尾片段\n{tail}",
            start = have + 1,
            end = want_to,
            count = want_to - have,
            acts = acts_outline.chars().take(4500).collect::<String>(),
        );
        let res = llm::chat_for_profile(
            cfg,
            profile,
            provider,
            vec![
                ChatMessage {
                    role: "system".to_string(),
                    content: "你是小说章节规划助手，只输出合法 YAML 的 chapters 列表。".to_string(),
                },
                ChatMessage {
                    role: "user".to_string(),
                    content: prompt,
                },
            ],
        )
        .await?;
        let batch = match parse_chapter_batch(&res.content) {
            Ok(b) => b,
            Err(_) => break, // 本批解析失败，停止扩写，保留已有结果
        };
        let before = chapters.len();
        for ch in batch {
            chapters.push(ch);
            if chapters.len() >= target {
                break;
            }
        }
        if chapters.len() == before {
            break; // 没有进展，避免死循环
        }
    }

    if chapters.is_empty() {
        anyhow::bail!("章表扩写失败：未能生成任何章节，请重试");
    }
    reindex_chapters(&mut chapters);
    serialize_chapters(&chapters)
}

pub async fn workflow_chat<F>(
    cfg: &crate::config::LlmConfig,
    slug: &str,
    step: &str,
    default_sub_step: &str,
    user_message: &str,
    selected_title: &str,
    cancel: Option<&std::sync::atomic::AtomicBool>,
    stream: bool,
    mut on_chunk: F,
) -> anyhow::Result<WorkflowChatResponse>
where
    F: FnMut(&str),
{
    if step == "title_pitch" {
        let confirmed = intake::load_or_detect_intake_confirmed(slug)?;
        seed_title_pitch_session(slug, &confirmed)?;
    }

    let mut session = load_session(slug, step, default_sub_step);
    if !selected_title.is_empty() {
        session.selected_title = selected_title.to_string();
    }

    let user_msg = user_message.trim();
    let select_title = step == "title_pitch" && user_msg == "__select_title__";
    let skip_title = step == "title_pitch" && user_msg == "__skip_title__";
    let skip_pitch = step == "title_pitch" && user_msg == "__skip_pitch__";

    if select_title {
        if !selected_title.trim().is_empty() {
            session.selected_title = selected_title.trim().to_string();
        }
        session.sub_step = "pitch".to_string();
        session.last_options = vec![];
        session.history.push(WorkflowTurn {
            role: "引路人".to_string(),
            content: format!(
                "已记下书名《{}》，下一步可继续聊或小酌一杯生成简介候选。",
                session.selected_title
            ),
        });
        save_session(slug, step, &session)?;
        return Ok(WorkflowChatResponse {
            message: format!(
                "已记下书名《{}》，下一步可继续聊或小酌一杯生成简介候选。",
                session.selected_title
            ),
            options: vec![],
            sub_step: "pitch".to_string(),
            artifact: None,
            chapters_artifact: None,
            session,
        });
    } else if skip_title {
        session.title_skipped = true;
        session.sub_step = "pitch".to_string();
        session.last_options = vec![];
        if session.selected_title.trim().is_empty() {
            if let Ok(meta) = project::get_meta(slug) {
                if !meta.title.trim().is_empty() {
                    session.selected_title = meta.title.trim().to_string();
                }
            }
        }
        session.history.push(WorkflowTurn {
            role: "引路人".to_string(),
            content: "已倒掉书名候选，直接进入简介步骤。".to_string(),
        });
        save_session(slug, step, &session)?;
        return Ok(WorkflowChatResponse {
            message: "已倒掉书名候选，直接进入简介步骤。".to_string(),
            options: vec![],
            sub_step: "pitch".to_string(),
            artifact: None,
            chapters_artifact: None,
            session,
        });
    } else if skip_pitch {
        session.pitch_skipped = true;
        session.confirmed_pitch = read_pitch_draft(slug);
        session.sub_step = "complete".to_string();
    } else if !user_msg.is_empty() {
        session.history.push(WorkflowTurn {
            role: "你".to_string(),
            content: user_msg.to_string(),
        });
    }

    let mut sub_step = if session.sub_step.is_empty() {
        default_sub_step.to_string()
    } else {
        session.sub_step.clone()
    };

    if step == "title_pitch" && sub_step == "complete" {
        let message = session
            .history
            .last()
            .map(|t| t.content.clone())
            .unwrap_or_else(|| "设定已齐，可以干杯进入大纲。".to_string());
        return Ok(WorkflowChatResponse {
            message,
            options: vec![],
            sub_step: "complete".to_string(),
            artifact: None,
            chapters_artifact: None,
            session,
        });
    }

    if step == "title_pitch" && session.title_skipped && sub_step == "titles" {
        sub_step = "pitch".to_string();
        session.sub_step = "pitch".to_string();
    }

    let system = workflow_system(slug, step)?;
    let transcript = format_history(&session.history);
    let (profile, provider) = crate::config::resolve_profile(cfg, "novel-intake")?;
    let meta = project::get_meta(slug)?;
    let target_chapters = meta.target_chapters.max(1) as usize;
    let instruction = step_instruction(step, &sub_step, &session.selected_title, target_chapters);
    let intake_ctx = if step == "title_pitch" {
        intake_context_for_workflow(slug)
    } else if step == "outline" {
        outline_context(slug, &meta)
    } else {
        String::new()
    };

    let user_content = if user_message.trim().is_empty() && session.history.is_empty() {
        if intake_ctx.is_empty() {
            format!("当前步骤：{step}/{sub_step}\n\n{instruction}")
        } else {
            format!(
                "当前步骤：{step}/{sub_step}\n\n{intake_ctx}\n\n{instruction}"
            )
        }
    } else {
        let ctx_block = if intake_ctx.is_empty() {
            String::new()
        } else {
            format!("{intake_ctx}\n\n")
        };
        format!(
            "当前步骤：{step}/{sub_step}\n\n{ctx_block}对话记录：\n{transcript}\n\n{instruction}"
        )
    };

    let build_messages = |extra_user_note: &str| -> Vec<ChatMessage> {
        let user_body = if extra_user_note.is_empty() {
            user_content.clone()
        } else {
            format!("{user_content}\n\n{extra_user_note}")
        };
        vec![
            ChatMessage {
                role: "system".to_string(),
                content: system.clone(),
            },
            ChatMessage {
                role: "user".to_string(),
                content: user_body,
            },
        ]
    };

    let mut parsed = parse_workflow_llm(
        &llm_workflow_round(
            cfg,
            profile,
            provider,
            build_messages(""),
            cancel,
            stream,
            &mut on_chunk,
        )
        .await?,
        &sub_step,
    )?;

    let needs_title_options =
        step == "title_pitch" && parsed.sub_step == "titles" && parsed.options.is_empty();
    let needs_pitch_options =
        step == "title_pitch" && parsed.sub_step == "pitch" && parsed.options.is_empty();

    if needs_title_options || needs_pitch_options {
        let retry_note = if needs_title_options {
            "上次回复缺少 options 书名数组或格式错误。请严格按示例重新输出：message + 4–6 个书名的 options + sub_step:\"titles\"。禁止 question 字段。"
        } else {
            "上次回复缺少 options 简介数组。请重新输出 message + 3–4 段简介 options + sub_step:\"pitch\"。"
        };
        parsed = parse_workflow_llm(
            &llm::chat_for_profile(cfg, profile, provider, build_messages(retry_note))
                .await?
                .content,
            &sub_step,
        )?;
    }

    if parsed.sub_step.is_empty() {
        parsed.sub_step = sub_step.clone();
    }

    if step == "title_pitch" && parsed.sub_step == "titles" && parsed.options.is_empty() {
        parsed.options = fallback_title_options(slug);
    }
    if step == "title_pitch" && parsed.sub_step == "titles" && parsed.options.is_empty() {
        anyhow::bail!("AI 未返回书名候选（options 为空），请检查模型配置后重试");
    }
    if step == "title_pitch" && parsed.sub_step == "pitch" && parsed.options.is_empty() {
        parsed.options = fallback_pitch_options(slug);
        if parsed.options.is_empty() {
            anyhow::bail!("AI 未返回简介候选（options 为空），请重试");
        }
        if parsed.message.trim().is_empty() {
            parsed.message =
                "模型没给出多版简介，先用设定阶段整理的这版；你也可以继续聊或自己写。".to_string();
        }
    }

    if step == "outline" {
        // 大纲那轮只生成 acts.md（小 JSON，避免章表过长被截断）。
        // 章节单独按分卷分批生成。
        // 触发重编卷章的条件：
        //   1) 本轮模型(重)写了大纲且内容与已存大纲不同（重写大纲 → 重编卷章）；
        //   2) 或现有章表数量不足目标（首次/未生成完整）。
        let prev_acts = project::read_text_file(slug, "outline/acts.md").unwrap_or_default();
        let new_acts = parsed.artifact.as_deref().map(|a| a.trim().to_string());
        let acts_outline = match new_acts.as_deref() {
            Some(a) if !a.is_empty() => a.to_string(),
            _ => prev_acts.clone(),
        };
        let existing = project::read_text_file(slug, "outline/chapters.yaml").unwrap_or_default();
        let existing_count = project::parse_chapters_yaml(&existing)
            .map(|c| c.len())
            .unwrap_or(0);
        let outline_changed = new_acts
            .as_deref()
            .map(|a| !a.is_empty() && a != prev_acts.trim())
            .unwrap_or(false);
        let need_generate =
            (outline_changed || existing_count < target_chapters) && acts_outline.len() >= 80;
        if need_generate {
            // 通知前端：大纲已写完，进入“生成章节”阶段。
            on_chunk(PHASE_MARK_CHAPTERS);
            // 大纲被重写时归档旧章表并从零重编；仅补足时以现有章表为种子。
            let seed: &str = if outline_changed {
                if existing_count > 0 {
                    let stamp = chrono::Local::now().format("%Y%m%d-%H%M%S");
                    let _ = project::write_text_file(
                        slug,
                        &format!("outline/archive/chapters-{stamp}.yaml"),
                        &existing,
                    );
                }
                ""
            } else {
                &existing
            };
            let expanded = expand_chapters_to_target(
                cfg,
                profile,
                provider,
                &acts_outline,
                seed,
                target_chapters,
            )
            .await?;
            project::save_chapters_yaml(slug, &expanded)?;
        }
        // chapters 已直接落盘，避免 apply_artifact 再次写入。
        parsed.chapters_artifact = None;
    }

    apply_artifact(
        slug,
        step,
        parsed.artifact.as_deref().unwrap_or_default(),
        parsed.chapters_artifact.as_deref(),
    )?;

    if step == "outline" || step == "structure" {
        // 这两个阶段只在左侧展示稿件，右侧不展示长回复过程。
        parsed.message = "已更新当前稿，可继续提修改意见。".to_string();
    }

    session.sub_step = parsed.sub_step.clone();
    session.last_options = parsed.options.clone();
    session.history.push(WorkflowTurn {
        role: "引路人".to_string(),
        content: parsed.message.clone(),
    });

    save_session(slug, step, &session)?;
    parsed.session = session;
    Ok(parsed)
}

pub fn apply_title_pitch(slug: &str, title: &str, pitch: &str) -> anyhow::Result<project::NovelMeta> {
    let mut meta = project::get_meta(slug)?;
    let final_title = if title.trim().is_empty() {
        if meta.title.trim().is_empty() {
            "未命名".to_string()
        } else {
            meta.title.trim().to_string()
        }
    } else {
        title.trim().to_string()
    };
    let final_pitch = if pitch.trim().is_empty() {
        let fallback = read_pitch_draft(slug);
        if fallback.trim().is_empty() {
            "（暂无简介）".to_string()
        } else {
            fallback
        }
    } else {
        pitch.trim().to_string()
    };
    meta.title = final_title;
    project::save_meta(slug, &meta)?;
    project::write_text_file(slug, "intake/pitch.md", &format!("# 简介\n\n{final_pitch}\n"))?;
    workflow::set_phase_checked(slug, "outline")
}

/// 进入写作前确保章表达到目标章数；不足则分批补足（绕开单次 max_tokens 截断）。
pub async fn ensure_chapters_meet_target(
    cfg: &crate::config::LlmConfig,
    slug: &str,
) -> anyhow::Result<usize> {
    let target = project::get_meta(slug)?.target_chapters.max(1) as usize;
    let seed = project::read_text_file(slug, "outline/chapters.yaml").unwrap_or_default();
    let count = project::parse_chapters_yaml(&seed).map(|c| c.len()).unwrap_or(0);
    if count >= target {
        return Ok(count);
    }
    let acts = project::read_text_file(slug, "outline/acts.md").unwrap_or_default();
    if acts.trim().len() < 80 {
        anyhow::bail!("大纲太短，无法补足章表，请先完善大纲");
    }
    let (profile, provider) = crate::config::resolve_profile(cfg, "novel-architect")?;
    let expanded = expand_chapters_to_target(cfg, profile, provider, &acts, &seed, target).await?;
    project::save_chapters_yaml(slug, &expanded)?;
    Ok(project::parse_chapters_yaml(&expanded).map(|c| c.len()).unwrap_or(0))
}

/// 结构重编：归档当前章表与已写正文，再基于大纲重新生成全新章节目录。
pub async fn regenerate_chapter_structure(
    cfg: &crate::config::LlmConfig,
    slug: &str,
) -> anyhow::Result<usize> {
    let acts = project::read_text_file(slug, "outline/acts.md").unwrap_or_default();
    if acts.trim().len() < 80 {
        anyhow::bail!("大纲为空或过短，无法重新生成目录，请先完善大纲");
    }

    // 1) 归档当前章表（保留旧目录，便于回溯）
    let current = project::read_text_file(slug, "outline/chapters.yaml").unwrap_or_default();
    let has_current = project::parse_chapters_yaml(&current)
        .map(|c| !c.is_empty())
        .unwrap_or(false);
    if has_current {
        let stamp = chrono::Local::now().format("%Y%m%d-%H%M%S");
        project::write_text_file(
            slug,
            &format!("outline/archive/chapters-{stamp}.yaml"),
            &current,
        )?;
    }

    // 2) 将已写正文归档为各章 v1（不丢失已有创作）
    project::snapshot_latest_drafts_as_v1(slug)?;

    // 3) 从零分批生成全新目录
    let target = project::get_meta(slug)?.target_chapters.max(1) as usize;
    let (profile, provider) = crate::config::resolve_profile(cfg, "novel-architect")?;
    let fresh = expand_chapters_to_target(cfg, profile, provider, &acts, "", target).await?;
    project::save_chapters_yaml(slug, &fresh)?;
    Ok(project::parse_chapters_yaml(&fresh).map(|c| c.len()).unwrap_or(0))
}

pub fn confirm_outline(slug: &str) -> anyhow::Result<project::NovelMeta> {
    let acts = project::read_text_file(slug, "outline/acts.md")?;
    if acts.trim().len() < 80 {
        anyhow::bail!("大纲太短，请继续与引路人完善后再确认");
    }
    let chapters_raw = project::read_text_file(slug, "outline/chapters.yaml")?;
    let chapters = project::parse_chapters_yaml(&chapters_raw)?;
    if chapters.is_empty() {
        anyhow::bail!("大纲阶段尚未生成可用章表，请继续让引路人补全卷章划分");
    }
    // 数量不强制等于目标（单次模型可能给不满）；仅要求结构正确：必须分卷。
    if chapters.iter().any(|c| c.volume.trim().is_empty()) {
        anyhow::bail!("章表存在未分卷章节，请让引路人按大纲分卷补齐后再开始梦游");
    }
    workflow::set_phase_checked(slug, "drafting")
}

pub async fn auto_draft_chapter<F>(
    cfg: &crate::config::LlmConfig,
    slug: &str,
    chapter_id: Option<String>,
    cancel: Option<&std::sync::atomic::AtomicBool>,
    stream: bool,
    mut on_chunk: F,
) -> anyhow::Result<AutoDraftResult>
where
    F: FnMut(&str),
{
    let chapters = project::list_chapters(slug)?;
    if chapters.is_empty() {
        anyhow::bail!("章表为空，请先完成章节划分");
    }

    let has_target_chapter = chapter_id.is_some();
    let ch = if let Some(ref id) = chapter_id {
        chapters
            .iter()
            .find(|c| c.id == *id)
            .ok_or_else(|| anyhow::anyhow!("未找到章节: {id}"))?
    } else {
        chapters
            .iter()
            .find(|c| c.status == "planned" || c.status == "drafting")
            .ok_or_else(|| {
                anyhow::anyhow!("没有待写章节（均为已完成或非 planned 状态）")
            })?
    };

    let outline = project::read_text_file(slug, "outline/acts.md").unwrap_or_default();
    let words = project::get_meta(slug)?.words_per_chapter;
    let _ = project::update_chapter_status(slug, &ch.id, "drafting");
    let user_message = format!(
        "请撰写章节正文。\n\n章节 id：{}\n标题：{}\n视角：{}\n本章要点：{}\n目标字数约：{}\n\n全书大纲摘录：\n{}\n\n\
         直接输出小说正文（Markdown），不要解释。",
        ch.id,
        ch.title,
        ch.pov,
        ch.premise,
        words,
        outline.chars().take(6000).collect::<String>()
    );

    let system = prompt::build_system_prompt("novel-writer", Some(slug))?;
    let (profile, provider) = crate::config::resolve_profile(cfg, "novel-writer")?;
    let messages = vec![
        ChatMessage {
            role: "system".to_string(),
            content: system,
        },
        ChatMessage {
            role: "user".to_string(),
            content: user_message,
        },
    ];

    refresh_task_state(
        slug,
        "writing",
        Some(ch.id.clone()),
        &format!("正在起草 {} {}", ch.id, ch.title),
    );
    append_task_log(
        slug,
        &format!("开始自动起草 {} {}", ch.id, ch.title),
    )?;

    let res = if stream {
        llm::chat_stream_for_profile(cfg, profile, provider, messages, cancel, |c| {
            on_chunk(c);
        })
        .await?
    } else {
        llm::chat_for_profile(cfg, profile, provider, messages).await?
    };
    let body = res.content.trim();
    if body.len() < 200 {
        anyhow::bail!("生成内容过短，请重试或手动说明要求");
    }

    let (filename, rewritten) = if has_target_chapter {
        project::rewrite_or_write_draft(slug, &ch.id, body)?
    } else {
        (project::write_draft(slug, &ch.id, body)?, false)
    };
    let (summary, review) = auto_summary_and_review(cfg, slug, ch, body).await?;
    let remaining = chapters
        .iter()
        .filter(|c| c.id != ch.id && (c.status == "planned" || c.status == "drafting"))
        .count();

    append_task_log(
        slug,
        &format!(
            "{} {} → {}（摘要已更新，审校{}，剩余约 {} 章待写）",
            if rewritten { "重写完成" } else { "完成" },
            ch.id,
            filename,
            if review.passed { "通过" } else { "有问题" },
            remaining
        ),
    )?;

    let msg = if remaining == 0 {
        "全部章节已起草一轮".to_string()
    } else {
        format!(
            "已写入 {}，摘要已更新（{} 字），审校{}，尚有 {remaining} 章可继续自动起草",
            filename,
            summary.chars().count(),
            if review.passed { "通过" } else { "有问题" }
        )
    };
    refresh_task_state(
        slug,
        if remaining == 0 { "idle" } else { "idle" },
        None,
        &msg,
    );

    Ok(AutoDraftResult {
        chapter_id: ch.id.clone(),
        chapter_title: ch.title.clone(),
        filename,
        content_preview: body.chars().take(400).collect(),
        done: remaining == 0,
        message: msg,
    })
}

pub fn append_task_log(slug: &str, line: &str) -> anyhow::Result<()> {
    let path = project::novel_root(slug).join("workflow").join("task-log.md");
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    use std::io::Write;
    let mut file = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&path)?;
    writeln!(file, "- {}", line.replace('\n', " "))?;
    Ok(())
}

pub fn read_task_log(slug: &str) -> String {
    project::read_text_file(slug, "workflow/task-log.md").unwrap_or_default()
}
