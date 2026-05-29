use serde::{Deserialize, Serialize};
use std::fs;

use crate::guides;
use crate::llm::{self, ChatMessage};
use crate::paths;
use crate::project;
use std::path::PathBuf;

pub const FIRST_QUESTION: &str = "先跟我说说这本书的世界观吧——世界大概长什么样？还有主角：叫什么、性格上你会怎么形容 TA？随便聊，不用一次说全。";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IntakeScript {
    pub opening: String,
    pub first_question: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IntakeTurn {
    pub role: String,
    pub content: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IntakeSettings {
    pub working_title: String,
    pub slug: String,
    pub genre: String,
    pub pov: String,
    pub tone: String,
    pub target_chapters: u32,
    pub words_per_chapter: u32,
    pub pitch_draft: String,
    pub author_note: String,
    pub world_md: String,
    pub characters_md: String,
    pub story_notes: String,
    #[serde(default)]
    pub title_confirmed: bool,
    #[serde(default)]
    pub pitch_confirmed: bool,
    #[serde(default)]
    pub confirmed_title: String,
    #[serde(default)]
    pub confirmed_pitch: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IntakeReadiness {
    pub ready: bool,
    pub reason: String,
}

/// 第一阶段用户已明确敲定的书名 / 简介
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct IntakeConfirmed {
    pub title_confirmed: bool,
    pub confirmed_title: String,
    pub pitch_confirmed: bool,
    pub confirmed_pitch: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct IntakeDraftSession {
    pub slug: String,
    pub history: Vec<IntakeTurn>,
    #[serde(default)]
    pub phase: String,
    /// 未发送的输入框草稿
    #[serde(default)]
    pub draft_input: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EnsureIntakeResult {
    pub slug: String,
    pub title: String,
    pub history: Vec<IntakeTurn>,
    pub phase: String,
    #[serde(default)]
    pub draft_input: String,
    pub created: bool,
}

pub fn load_script(guide_id: &str) -> anyhow::Result<IntakeScript> {
    let guide = guides::get_guide(guide_id)?;
    Ok(IntakeScript {
        opening: guide.opening.trim().to_string(),
        first_question: FIRST_QUESTION.to_string(),
    })
}

fn format_history(history: &[IntakeTurn]) -> String {
    history
        .iter()
        .map(|t| format!("【{}】\n{}", t.role, t.content))
        .collect::<Vec<_>>()
        .join("\n\n")
}

fn confirmed_path(slug: &str) -> PathBuf {
    project::novel_root(slug).join("intake").join("confirmed.json")
}

fn guide_asks_title(content: &str) -> bool {
    content.contains("书名")
        || content.contains("还没有名字")
        || (content.contains("名字") && content.contains("书"))
        || (content.contains("叫什么") && content.contains("书"))
}

fn guide_asks_pitch(content: &str) -> bool {
    content.contains("简介")
        || content.contains("梗概")
        || content.contains("故事简介")
        || (content.contains("介绍") && content.contains("读者"))
}

fn normalize_title_text(raw: &str) -> String {
    raw.trim()
        .trim_matches(|c| c == '《' || c == '》' || c == '"' || c == '"' || c == '\'')
        .trim()
        .to_string()
}

fn extract_title_from_answer(text: &str) -> Option<String> {
    let t = text.trim();
    if t.is_empty() {
        return None;
    }
    let chars: Vec<char> = t.chars().collect();
    for (i, &ch) in chars.iter().enumerate() {
        if ch == '《' {
            for (j, &end) in chars.iter().enumerate().skip(i + 1) {
                if end == '》' {
                    let title: String = chars[i + 1..j].iter().collect();
                    let title = normalize_title_text(&title);
                    if title.len() >= 2 {
                        return Some(title);
                    }
                }
            }
        }
    }
    for prefix in ["叫", "书名是", "就叫", "叫做", "书名"] {
        if let Some(rest) = t.strip_prefix(prefix) {
            let title = normalize_title_text(rest);
            if title.len() >= 2 && title.len() <= 40 {
                return Some(title);
            }
        }
    }
    None
}

fn user_declined(text: &str) -> bool {
    let t = text.trim();
    t.contains("还没想好")
        || t.contains("暂时没有")
        || t.contains("不确定")
        || t.contains("再说吧")
        || t == "没有"
        || t == "无"
}

pub fn parse_conversation_md(text: &str) -> Vec<IntakeTurn> {
    let mut turns = Vec::new();
    let mut role = String::new();
    let mut content = String::new();
    for line in text.lines() {
        if line.starts_with('【') && line.ends_with('】') && line.chars().count() >= 3 {
            if !role.is_empty() {
                turns.push(IntakeTurn {
                    role: role.clone(),
                    content: content.trim().to_string(),
                });
                content.clear();
            }
            role = line.chars().skip(1).take(line.chars().count() - 2).collect();
        } else if !role.is_empty() {
            if !content.is_empty() {
                content.push('\n');
            }
            content.push_str(line);
        }
    }
    if !role.is_empty() {
        turns.push(IntakeTurn {
            role,
            content: content.trim().to_string(),
        });
    }
    turns
}

pub fn detect_intake_confirmed(history: &[IntakeTurn], settings: &IntakeSettings) -> IntakeConfirmed {
    let mut out = IntakeConfirmed::default();
    for (i, turn) in history.iter().enumerate() {
        if turn.role == "你" {
            continue;
        }
        if guide_asks_title(&turn.content) {
            if let Some(user) = history.get(i + 1) {
                if user.role == "你" && !user_declined(&user.content) {
                    if let Some(title) = extract_title_from_answer(&user.content) {
                        out.title_confirmed = true;
                        out.confirmed_title = title;
                    }
                }
            }
        }
        if guide_asks_pitch(&turn.content) {
            if let Some(user) = history.get(i + 1) {
                if user.role == "你" && !user_declined(&user.content) && user.content.trim().len() >= 40
                {
                    out.pitch_confirmed = true;
                    out.confirmed_pitch = user.content.trim().to_string();
                }
            }
        }
    }
    if settings.title_confirmed {
        out.title_confirmed = true;
        if !settings.confirmed_title.trim().is_empty() {
            out.confirmed_title = normalize_title_text(&settings.confirmed_title);
        } else if !settings.working_title.trim().is_empty() {
            out.confirmed_title = normalize_title_text(&settings.working_title);
        }
    } else if out.title_confirmed && out.confirmed_title.is_empty() {
        out.confirmed_title = normalize_title_text(&settings.working_title);
    }
    if settings.pitch_confirmed {
        out.pitch_confirmed = true;
        if !settings.confirmed_pitch.trim().is_empty() {
            out.confirmed_pitch = settings.confirmed_pitch.trim().to_string();
        } else if !settings.pitch_draft.trim().is_empty() {
            out.confirmed_pitch = settings.pitch_draft.trim().to_string();
        }
    }
    out
}

pub fn save_intake_confirmed(slug: &str, confirmed: &IntakeConfirmed) -> anyhow::Result<()> {
    let path = confirmed_path(slug);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(path, serde_json::to_string_pretty(confirmed)?)?;
    Ok(())
}

pub fn load_or_detect_intake_confirmed(slug: &str) -> anyhow::Result<IntakeConfirmed> {
    let path = confirmed_path(slug);
    if path.exists() {
        let text = fs::read_to_string(&path)?;
        return Ok(serde_json::from_str(&text)?);
    }
    let conv = project::read_text_file(slug, "intake/conversation.md").unwrap_or_default();
    if conv.trim().is_empty() {
        return Ok(IntakeConfirmed::default());
    }
    let history = parse_conversation_md(&conv);
    let meta = project::get_meta(slug)?;
    let pitch = project::read_text_file(slug, "intake/pitch.md").unwrap_or_default();
    let pitch_body = pitch
        .lines()
        .skip_while(|l| l.starts_with('#'))
        .collect::<Vec<_>>()
        .join("\n")
        .trim()
        .to_string();
    let settings = IntakeSettings {
        working_title: meta.title.clone(),
        slug: meta.slug.clone(),
        genre: meta.genre.clone(),
        pov: meta.pov.clone(),
        tone: meta.tone.clone(),
        target_chapters: meta.target_chapters,
        words_per_chapter: meta.words_per_chapter,
        pitch_draft: pitch_body,
        author_note: String::new(),
        world_md: String::new(),
        characters_md: String::new(),
        story_notes: String::new(),
        title_confirmed: false,
        pitch_confirmed: false,
        confirmed_title: String::new(),
        confirmed_pitch: String::new(),
    };
    let confirmed = detect_intake_confirmed(&history, &settings);
    if confirmed.title_confirmed || confirmed.pitch_confirmed {
        save_intake_confirmed(slug, &confirmed)?;
    }
    Ok(confirmed)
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

fn default_intake_title() -> String {
    format!(
        "【{}】未命名",
        chrono::Local::now().format("%Y-%m-%d")
    )
}

fn intake_draft_path(guide_id: &str) -> PathBuf {
    paths::novels_root()
        .join("_intake_drafts")
        .join(format!("{guide_id}.json"))
}

fn unique_slug(base: &str, guide_id: &str) -> String {
    let mut slug = project::slugify(base);
    if slug.is_empty() {
        slug = "unnamed".to_string();
    }
    if !project::novel_root(&slug).exists() {
        return slug;
    }
    let with_guide = format!("{slug}-{guide_id}");
    if !project::novel_root(&with_guide).exists() {
        return with_guide;
    }
    let with_ts = format!(
        "{with_guide}-{}",
        chrono::Local::now().format("%Y%m%d")
    );
    slugify_fallback(&with_ts)
}

fn slugify_fallback(s: &str) -> String {
    project::slugify(s)
}

/// 进入设定聊天：
/// - 指定 slug 时恢复该书
/// - 未指定时一律新建（不按 guide 自动复用旧草稿）
pub fn ensure_intake_novel(guide_id: &str, target_slug: Option<&str>) -> anyhow::Result<EnsureIntakeResult> {
    if let Some(slug) = target_slug {
        if !slug.trim().is_empty() && project::novel_root(slug).exists() {
            let meta = project::get_meta(slug)?;
            let session = load_settings_chat_session(slug).unwrap_or(IntakeDraftSession {
                slug: slug.to_string(),
                history: vec![],
                phase: "intro".to_string(),
                draft_input: String::new(),
            });
            let phase = if session.phase.is_empty() {
                meta.phase.clone()
            } else {
                session.phase
            };
            return Ok(EnsureIntakeResult {
                slug: slug.to_string(),
                title: meta.title,
                history: session.history,
                phase,
                draft_input: session.draft_input,
                created: false,
            });
        }
    }

    let title = default_intake_title();
    let slug = unique_slug(&title, guide_id);
    project::create_novel(&slug, &title)?;

    let meta = project::NovelMeta {
        title: title.clone(),
        slug: slug.clone(),
        genre: String::new(),
        pov: "第三人称有限".to_string(),
        tone: String::new(),
        target_chapters: 30,
        words_per_chapter: 3000,
        language: "zh-CN".to_string(),
        phase: "settings_chat".to_string(),
        guide_id: Some(guide_id.to_string()),
    };
    project::save_meta(&slug, &meta)?;

    let intake_dir = project::novel_root(&slug).join("intake");
    fs::create_dir_all(&intake_dir)?;
    fs::create_dir_all(project::novel_root(&slug).join("workflow"))?;
    fs::write(
        intake_dir.join("guide.yaml"),
        format!("guide_id: {}\n", guide_id),
    )?;

    let session = IntakeDraftSession {
        slug: slug.clone(),
        history: vec![],
        phase: "intro".to_string(),
        draft_input: String::new(),
    };
    save_intake_draft(guide_id, &session)?;

    Ok(EnsureIntakeResult {
        slug,
        title,
        history: vec![],
        phase: "intro".to_string(),
        draft_input: String::new(),
        created: true,
    })
}

pub fn save_intake_progress(
    guide_id: &str,
    slug: &str,
    history: &[IntakeTurn],
    phase: &str,
    draft_input: &str,
) -> anyhow::Result<()> {
    if slug.is_empty() {
        anyhow::bail!("无效 slug");
    }
    project::write_text_file(
        slug,
        "intake/conversation.md",
        &format!("# 设定对话\n\n{}", format_history(history)),
    )?;
    let session = IntakeDraftSession {
        slug: slug.to_string(),
        history: history.to_vec(),
        phase: phase.to_string(),
        draft_input: draft_input.to_string(),
    };
    project::write_text_file(
        slug,
        "workflow/settings-chat.json",
        &serde_json::to_string_pretty(&session)?,
    )?;
    save_intake_draft(guide_id, &session)?;
    Ok(())
}

fn load_settings_chat_session(slug: &str) -> Option<IntakeDraftSession> {
    let path = project::novel_root(slug).join("workflow/settings-chat.json");
    if !path.exists() {
        return None;
    }
    let text = fs::read_to_string(path).ok()?;
    serde_json::from_str(&text).ok()
}

pub fn save_intake_draft(guide_id: &str, session: &IntakeDraftSession) -> anyhow::Result<()> {
    let path = intake_draft_path(guide_id);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(path, serde_json::to_string_pretty(session)?)?;
    Ok(())
}

pub fn clear_intake_draft(guide_id: &str) -> anyhow::Result<()> {
    let path = intake_draft_path(guide_id);
    if path.exists() {
        fs::remove_file(path)?;
    }
    Ok(())
}

/// 去掉最后一条引路人消息（当前待答问题），返回精简后的记录与被撤下的文案
pub fn peel_last_guide_question(history: &[IntakeTurn]) -> anyhow::Result<(Vec<IntakeTurn>, String)> {
    let Some(last) = history.last() else {
        anyhow::bail!("对话为空");
    };
    if last.role == "你" {
        anyhow::bail!("当前没有待回答的引路人问题");
    }
    let skipped = last.content.clone();
    let trimmed = history[..history.len() - 1].to_vec();
    Ok((trimmed, skipped))
}

pub async fn swap_intake_question(
    cfg: &crate::config::LlmConfig,
    guide_id: &str,
    history: &[IntakeTurn],
    user_answer_count: usize,
) -> anyhow::Result<String> {
    swap_intake_question_with_llm(cfg, guide_id, history, user_answer_count, None, false, |_| {})
        .await
}

pub async fn swap_intake_question_stream<F>(
    cfg: &crate::config::LlmConfig,
    guide_id: &str,
    history: &[IntakeTurn],
    user_answer_count: usize,
    cancel: Option<&std::sync::atomic::AtomicBool>,
    on_chunk: F,
) -> anyhow::Result<String>
where
    F: FnMut(&str),
{
    swap_intake_question_with_llm(
        cfg,
        guide_id,
        history,
        user_answer_count,
        cancel,
        true,
        on_chunk,
    )
    .await
}

pub async fn generate_next_question(
    cfg: &crate::config::LlmConfig,
    guide_id: &str,
    history: &[IntakeTurn],
    user_answer_count: usize,
) -> anyhow::Result<String> {
    generate_next_question_with_llm(
        cfg,
        guide_id,
        history,
        user_answer_count,
        None,
        false,
        |_| {},
    )
    .await
}

pub async fn synthesize_settings(
    cfg: &crate::config::LlmConfig,
    guide_id: &str,
    history: &[IntakeTurn],
) -> anyhow::Result<IntakeSettings> {
    let skill = guides::build_intake_system(guide_id)?;
    let transcript = format_history(history);
    let (profile, provider) = crate::config::resolve_profile(cfg, "novel-intake")?;

    let messages = vec![
        ChatMessage {
            role: "system".to_string(),
            content: skill,
        },
        ChatMessage {
            role: "user".to_string(),
            content: format!(
                "第一阶段设定聊天已全部结束。请根据对话收束为结构化设定（书名可在下一阶段再定，working_title 可为暂定名）。\n\
                只输出 JSON，字段：\n\
                working_title, slug, genre, pov, tone, target_chapters, words_per_chapter,\n\
                pitch_draft（2-5句暂定简介）, author_note,\n\
                world_md（Markdown 世界观，可较长）,\n\
                characters_md（Markdown 主要人物）,\n\
                story_notes（Markdown 创作要点、冲突、禁忌）,\n\
                title_confirmed（bool：对话中用户是否已明确选定书名）,\n\
                pitch_confirmed（bool：对话中用户是否已明确给出定稿简介）,\n\
                confirmed_title（若 title_confirmed 为 true）,\n\
                confirmed_pitch（若 pitch_confirmed 为 true）\n\n\
                篇幅提取（重要）：若对话中用户已谈到篇幅/体量（如总章数、总字数、是长篇/短篇、连载规模等），\n\
                必须据此推算并填写 target_chapters（总章数，整数）与 words_per_chapter（每章约字数，整数），\n\
                不要忽略用户已表达的篇幅意图，也不要随意套用默认值；\n\
                例如用户说“写 150 章”则 target_chapters=150，说“百万字长篇”则按合理每章字数推算总章数。\n\
                仅当对话完全没有任何篇幅信息时，才用 target_chapters=30、words_per_chapter=3000 作为兜底。\n\n\
                slug 规则：小写英文或拼音连字符 ≤48 字符。\n\n\
                对话记录：\n{transcript}"
            ),
        },
    ];

    let res = llm::chat_for_profile(cfg, profile, provider, messages).await?;
    let raw: RawIntakeSettings = serde_json::from_str(extract_json_block(&res.content))
        .map_err(|e| anyhow::anyhow!("设定 JSON 解析失败: {e}"))?;
    let mut settings = raw.into_settings();
    settings.slug = project::slugify(&settings.slug);
    if settings.slug.is_empty() {
        settings.slug = project::slugify(&settings.working_title);
    }
    Ok(settings)
}

/// 宽松解析 AI 返回的设定：字符串/数字字段允许 null 或缺失，统一回落默认值。
#[derive(Debug, Default, Deserialize)]
struct RawIntakeSettings {
    #[serde(default)]
    working_title: Option<String>,
    #[serde(default)]
    slug: Option<String>,
    #[serde(default)]
    genre: Option<String>,
    #[serde(default)]
    pov: Option<String>,
    #[serde(default)]
    tone: Option<String>,
    #[serde(default)]
    target_chapters: Option<u32>,
    #[serde(default)]
    words_per_chapter: Option<u32>,
    #[serde(default)]
    pitch_draft: Option<String>,
    #[serde(default)]
    author_note: Option<String>,
    #[serde(default)]
    world_md: Option<String>,
    #[serde(default)]
    characters_md: Option<String>,
    #[serde(default)]
    story_notes: Option<String>,
    #[serde(default)]
    title_confirmed: Option<bool>,
    #[serde(default)]
    pitch_confirmed: Option<bool>,
    #[serde(default)]
    confirmed_title: Option<String>,
    #[serde(default)]
    confirmed_pitch: Option<String>,
}

impl RawIntakeSettings {
    fn into_settings(self) -> IntakeSettings {
        IntakeSettings {
            working_title: self.working_title.unwrap_or_default(),
            slug: self.slug.unwrap_or_default(),
            genre: self.genre.unwrap_or_default(),
            pov: self.pov.unwrap_or_else(|| "第三人称有限".to_string()),
            tone: self.tone.unwrap_or_default(),
            target_chapters: self.target_chapters.unwrap_or(30),
            words_per_chapter: self.words_per_chapter.unwrap_or(3000),
            pitch_draft: self.pitch_draft.unwrap_or_default(),
            author_note: self.author_note.unwrap_or_default(),
            world_md: self.world_md.unwrap_or_default(),
            characters_md: self.characters_md.unwrap_or_default(),
            story_notes: self.story_notes.unwrap_or_default(),
            title_confirmed: self.title_confirmed.unwrap_or(false),
            pitch_confirmed: self.pitch_confirmed.unwrap_or(false),
            confirmed_title: self.confirmed_title.unwrap_or_default(),
            confirmed_pitch: self.confirmed_pitch.unwrap_or_default(),
        }
    }
}

pub async fn evaluate_intake_readiness(
    cfg: &crate::config::LlmConfig,
    guide_id: &str,
    history: &[IntakeTurn],
) -> anyhow::Result<IntakeReadiness> {
    if history.is_empty() {
        return Ok(IntakeReadiness {
            ready: false,
            reason: "先聊出故事核心设定。".to_string(),
        });
    }
    let transcript = format_history(history);
    let skill = guides::build_intake_system(guide_id)?;
    let (profile, provider) = crate::config::resolve_profile(cfg, "novel-intake")?;
    let messages = vec![
        ChatMessage {
            role: "system".to_string(),
            content: skill,
        },
        ChatMessage {
            role: "user".to_string(),
            content: format!(
                "判断这段设定对话是否已经足够支撑一个完整长篇故事开写。\n\
                评估维度：世界观、主角动机、核心冲突、主线目标、风格边界。\n\
                如果信息不足，ready=false；如果已足够，ready=true。\n\
                只输出 JSON：{{\"ready\": true/false, \"reason\": \"一句中文提示（不超过30字）\"}}\n\n\
                对话记录：\n{transcript}"
            ),
        },
    ];
    let res = llm::chat_for_profile(cfg, profile, provider, messages).await?;
    #[derive(Deserialize)]
    struct ReadinessWrap {
        ready: bool,
        reason: String,
    }
    let wrap: ReadinessWrap = serde_json::from_str(extract_json_block(&res.content))?;
    Ok(IntakeReadiness {
        ready: wrap.ready,
        reason: wrap.reason.trim().to_string(),
    })
}

/// 结束设定聊天：更新已有书籍，进入书名简介阶段
pub fn finalize_settings_chat(
    guide_id: &str,
    slug: &str,
    settings: &IntakeSettings,
    history: &[IntakeTurn],
) -> anyhow::Result<String> {
    if !project::novel_root(slug).exists() {
        anyhow::bail!("项目不存在: {}", slug);
    }

    let mut meta = project::get_meta(slug)?;
    if settings.working_title.trim().len() > 0 {
        meta.title = settings.working_title.clone();
    }
    meta.genre = settings.genre.clone();
    meta.pov = settings.pov.clone();
    meta.tone = settings.tone.clone();
    meta.target_chapters = settings.target_chapters;
    meta.words_per_chapter = settings.words_per_chapter;
    meta.phase = "title_pitch".to_string();
    meta.guide_id = Some(guide_id.to_string());
    project::save_meta(slug, &meta)?;

    let intake_dir = project::novel_root(slug).join("intake");
    fs::create_dir_all(&intake_dir)?;
    fs::create_dir_all(project::novel_root(slug).join("workflow"))?;
    fs::write(
        intake_dir.join("pitch.md"),
        format!("# 简介（暂定）\n\n{}\n", settings.pitch_draft),
    )?;
    fs::write(
        intake_dir.join("conversation.md"),
        format_history(history),
    )?;
    fs::write(
        intake_dir.join("author-note.md"),
        format!("# 搭档笔记\n\n{}\n", settings.author_note),
    )?;
    fs::write(
        intake_dir.join("guide.yaml"),
        format!("guide_id: {}\n", guide_id),
    )?;
    fs::write(
        intake_dir.join("story-notes.md"),
        format!("# 创作要点\n\n{}\n", settings.story_notes),
    )?;
    project::write_text_file(slug, "bible/world.md", &settings.world_md)?;
    project::write_text_file(slug, "bible/characters/main.md", &settings.characters_md)?;

    let confirmed = detect_intake_confirmed(history, settings);
    save_intake_confirmed(slug, &confirmed)?;

    let _ = clear_intake_draft(guide_id);
    Ok(slug.to_string())
}

pub async fn generate_next_question_stream<F>(
    cfg: &crate::config::LlmConfig,
    guide_id: &str,
    history: &[IntakeTurn],
    user_answer_count: usize,
    cancel: Option<&std::sync::atomic::AtomicBool>,
    on_chunk: F,
) -> anyhow::Result<String>
where
    F: FnMut(&str),
{
    generate_next_question_with_llm(
        cfg,
        guide_id,
        history,
        user_answer_count,
        cancel,
        true,
        on_chunk,
    )
    .await
}

async fn swap_intake_question_with_llm<F>(
    cfg: &crate::config::LlmConfig,
    guide_id: &str,
    history: &[IntakeTurn],
    user_answer_count: usize,
    cancel: Option<&std::sync::atomic::AtomicBool>,
    stream: bool,
    mut on_chunk: F,
) -> anyhow::Result<String>
where
    F: FnMut(&str),
{
    let (trimmed, skipped) = peel_last_guide_question(history)?;
    generate_alternate_question_with_llm(
        cfg,
        guide_id,
        &trimmed,
        user_answer_count,
        &skipped,
        cancel,
        stream,
        &mut on_chunk,
    )
    .await
}

async fn generate_alternate_question_with_llm<F>(
    cfg: &crate::config::LlmConfig,
    guide_id: &str,
    history: &[IntakeTurn],
    user_answer_count: usize,
    skipped_question: &str,
    cancel: Option<&std::sync::atomic::AtomicBool>,
    stream: bool,
    on_chunk: &mut F,
) -> anyhow::Result<String>
where
    F: FnMut(&str),
{
    let skill = guides::build_intake_system(guide_id)?;
    let transcript = format_history(history);
    let (profile, provider) = crate::config::resolve_profile(cfg, "novel-intake")?;
    let messages = vec![
        ChatMessage {
            role: "system".to_string(),
            content: skill,
        },
        ChatMessage {
            role: "user".to_string(),
            content: format!(
                "用户已回答 {user_answer_count} 轮（用户点「换张菜单」跳过上一问，**不计入**回答轮数）。\n\
                用户不想回答你刚才这个问题，请**换一个完全不同的角度**重新提问，不要复述或微调原问题。\n\
                被跳过的问题：\n{skipped_question}\n\n\
                只输出 JSON：{{\"question\": \"你的新问题\"}}\n\n\
                对话记录（不含被跳过的问题）：\n{transcript}"
            ),
        },
    ];

    parse_question_from_llm(
        cfg,
        profile,
        provider,
        messages,
        cancel,
        stream,
        on_chunk,
    )
    .await
}

async fn generate_next_question_with_llm<F>(
    cfg: &crate::config::LlmConfig,
    guide_id: &str,
    history: &[IntakeTurn],
    user_answer_count: usize,
    cancel: Option<&std::sync::atomic::AtomicBool>,
    stream: bool,
    mut on_chunk: F,
) -> anyhow::Result<String>
where
    F: FnMut(&str),
{
    let skill = guides::build_intake_system(guide_id)?;
    let transcript = format_history(history);
    let (profile, provider) = crate::config::resolve_profile(cfg, "novel-intake")?;
    let messages = vec![
        ChatMessage {
            role: "system".to_string(),
            content: skill,
        },
        ChatMessage {
            role: "user".to_string(),
            content: format!(
                "用户已回答 {user_answer_count} 轮（含首问）。根据完整对话，提出**下一个且仅一个**问题。\n\
                缺什么问什么。只输出 JSON：{{\"question\": \"你的问题\"}}\n\n\
                对话记录：\n{transcript}"
            ),
        },
    ];

    parse_question_from_llm(
        cfg,
        profile,
        provider,
        messages,
        cancel,
        stream,
        &mut on_chunk,
    )
    .await
}

async fn parse_question_from_llm<F>(
    cfg: &crate::config::LlmConfig,
    profile: &crate::config::Profile,
    provider: &crate::config::Provider,
    messages: Vec<ChatMessage>,
    cancel: Option<&std::sync::atomic::AtomicBool>,
    stream: bool,
    on_chunk: &mut F,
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

    #[derive(Deserialize)]
    struct Wrap {
        question: String,
    }
    let w: Wrap = serde_json::from_str(extract_json_block(&res.content))?;
    let q = w.question.trim().to_string();
    if q.is_empty() {
        anyhow::bail!("模型未返回有效问题");
    }
    Ok(q)
}
