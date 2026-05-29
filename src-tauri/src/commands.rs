use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use tauri::{AppHandle, Emitter, State};

use crate::app_log;
use crate::cancel::LlmCancelState;

use crate::config::{
    self, ApiKeyEntry, LlmConfig, ProviderPreset, ensure_provider, list_api_key_entries,
    preset_by_id, provider_presets,
};
use crate::llm::{self, ChatMessage, ChatRequest, ChatResponse};
use crate::paths;
use crate::project::{self, ChapterEntry, NovelMeta, NovelSummary};
use crate::workflow::PhasePlan;
use crate::prompt;
use crate::secrets;
use crate::continuity::{self, ContinuityReview};
use crate::guides::{self, GuideInfo};
use crate::intake::{
    self, EnsureIntakeResult, IntakeReadiness, IntakeScript, IntakeSettings, IntakeTurn,
};
use crate::novel_flow::{
    self, AutoDraftResult, TaskState, WorkflowChatResponse, WorkflowSession,
};
use crate::workflow::{self, RunRoleStepResult, RoleInfo};

fn command_error(command: &'static str, err: impl std::fmt::Display) -> String {
    let msg = err.to_string();
    app_log::log_error(&format!("[command:{command}] {msg}"));
    msg
}

#[derive(Serialize)]
pub struct HealthCheck {
    pub ok: bool,
    pub version: String,
}

#[derive(Serialize)]
pub struct AppPaths {
    pub novels_root: String,
    pub config_dir: String,
    pub repo_root: String,
}

#[derive(Serialize)]
pub struct DataRootInfo {
    pub current_root: String,
    pub default_root: String,
    pub using_default: bool,
}

#[derive(Serialize, Deserialize)]
pub struct ModelPreset {
    pub id: String,
    pub label: String,
    pub kind: String,
    pub model: String,
}

#[derive(Deserialize)]
struct PresetsFile {
    presets: Vec<ModelPreset>,
}

#[derive(Serialize)]
pub struct TestProviderResult {
    pub ok: bool,
    pub message: String,
}

#[derive(Clone, Serialize)]
pub struct ChatStreamEvent {
    pub chunk: String,
    pub done: bool,
}

fn emit_stream(app: &AppHandle, chunk: &str, done: bool) {
    let _ = app.emit(
        "chat-stream",
        ChatStreamEvent {
            chunk: chunk.to_string(),
            done,
        },
    );
}

#[derive(Deserialize)]
pub struct CreateNovelRequest {
    pub title: String,
    #[serde(default)]
    pub slug: Option<String>,
}

#[derive(Serialize)]
pub struct CreateNovelResult {
    pub slug: String,
}

#[derive(Deserialize)]
pub struct RunRoleStepRequest {
    pub slug: String,
    pub role_skill: String,
    pub user_message: String,
    #[serde(default)]
    pub stream: bool,
}

#[derive(Deserialize)]
pub struct WriteDraftRequest {
    pub slug: String,
    pub chapter_id: String,
    pub content: String,
}

#[derive(Deserialize)]
pub struct UpdateChapterMetaRequest {
    pub slug: String,
    pub chapter_id: String,
    #[serde(default)]
    pub title: Option<String>,
    #[serde(default)]
    pub premise: Option<String>,
}

#[derive(Serialize)]
pub struct WriteDraftResult {
    pub filename: String,
}

#[derive(Serialize)]
pub struct ApiKeyStatus {
    pub ref_name: String,
    pub configured: bool,
}

#[tauri::command]
pub fn health_check() -> HealthCheck {
    HealthCheck {
        ok: true,
        version: env!("CARGO_PKG_VERSION").to_string(),
    }
}

#[tauri::command]
pub fn log_error_message(message: String) {
    let msg = message.trim();
    if msg.is_empty() {
        return;
    }
    app_log::log_error(msg);
}

/// 前端用户行为日志（进入页面、点击按钮等），便于后续 AI 定位问题。
#[tauri::command]
pub fn log_action(kind: String, detail: String) {
    let kind = kind.trim();
    let detail = detail.trim();
    if kind.is_empty() && detail.is_empty() {
        return;
    }
    app_log::log_action(kind, detail);
}

#[tauri::command]
pub fn get_app_paths() -> AppPaths {
    AppPaths {
        novels_root: paths::novels_root().to_string_lossy().to_string(),
        config_dir: paths::user_config_dir().to_string_lossy().to_string(),
        repo_root: paths::repo_root().to_string_lossy().to_string(),
    }
}

#[tauri::command]
pub fn get_data_root_info() -> DataRootInfo {
    let current = paths::data_root();
    let default_root = paths::default_data_root();
    DataRootInfo {
        current_root: current.to_string_lossy().to_string(),
        default_root: default_root.to_string_lossy().to_string(),
        using_default: current == default_root,
    }
}

#[tauri::command]
pub fn set_data_root(path: String) -> Result<DataRootInfo, String> {
    let raw = path.trim();
    if raw.is_empty() {
        paths::reset_data_root_to_default().map_err(|e| command_error("set_data_root", e))?;
    } else {
        let target = PathBuf::from(raw);
        paths::migrate_data_root(&target).map_err(|e| command_error("set_data_root", e))?;
    }
    Ok(get_data_root_info())
}

#[tauri::command]
pub fn list_novels() -> Result<Vec<String>, String> {
    project::list_novel_slugs().map_err(|e| command_error("list_novels", e))
}

#[tauri::command]
pub fn create_novel(req: CreateNovelRequest) -> Result<CreateNovelResult, String> {
    let slug = req
        .slug
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| project::slugify(&req.title));
    project::create_novel(&slug, &req.title)
        .map_err(|e| command_error("create_novel", e))?;
    Ok(CreateNovelResult { slug })
}

#[tauri::command]
pub fn get_novel_meta(slug: String) -> Result<NovelMeta, String> {
    project::get_meta(&slug).map_err(|e| command_error("get_novel_meta", e))
}

#[derive(Serialize)]
pub struct NovelWorkspace {
    pub meta: NovelMeta,
    pub guide: Option<GuideInfo>,
    pub phase_plan: PhasePlan,
    pub pitch_excerpt: String,
}

#[tauri::command]
pub fn list_novel_summaries() -> Result<Vec<NovelSummary>, String> {
    project::list_novel_summaries().map_err(|e| command_error("list_novel_summaries", e))
}

#[tauri::command]
pub fn get_novel_workspace(slug: String) -> Result<NovelWorkspace, String> {
    let meta = project::get_meta(&slug).map_err(|e| command_error("get_novel_workspace", e))?;
    let guide = meta
        .guide_id
        .as_deref()
        .and_then(|id| guides::get_guide(id).ok());
    let phase_plan = workflow::phase_plan(workflow::normalize_phase(&meta.phase));
    let pitch = project::read_text_file(&slug, "intake/pitch.md").unwrap_or_default();
    let pitch_excerpt: String = pitch.chars().take(280).collect();
    Ok(NovelWorkspace {
        meta,
        guide,
        phase_plan,
        pitch_excerpt,
    })
}

#[tauri::command]
pub fn advance_novel_phase(slug: String) -> Result<NovelMeta, String> {
    let meta = project::get_meta(&slug).map_err(|e| command_error("advance_novel_phase", e))?;
    let current = workflow::normalize_phase(&meta.phase);
    let next = workflow::next_phase_id(current)
        .ok_or_else(|| "已是最终阶段，无需推进".to_string())?;
    project::set_phase(&slug, next).map_err(|e| command_error("advance_novel_phase", e))
}

#[tauri::command]
pub fn write_project_file(
    slug: String,
    relative_path: String,
    content: String,
) -> Result<(), String> {
    project::write_text_file(&slug, &relative_path, &content)
        .map_err(|e| command_error("write_project_file", e))
}

#[tauri::command]
pub fn read_task_log(slug: String) -> Result<String, String> {
    Ok(novel_flow::read_task_log(&slug))
}

#[tauri::command]
pub fn list_chapters(slug: String) -> Result<Vec<ChapterEntry>, String> {
    project::list_chapters(&slug).map_err(|e| command_error("list_chapters", e))
}

#[tauri::command]
pub fn list_chapter_drafts(slug: String) -> Result<Vec<project::DraftFileEntry>, String> {
    project::list_chapter_drafts(&slug).map_err(|e| command_error("list_chapter_drafts", e))
}

#[tauri::command]
pub fn list_chapter_versions(
    slug: String,
    chapter_id: String,
) -> Result<Vec<project::DraftFileEntry>, String> {
    project::list_chapter_versions(&slug, &chapter_id)
        .map_err(|e| command_error("list_chapter_versions", e))
}

#[tauri::command]
pub fn read_chapter_version(slug: String, chapter_id: String, version: u32) -> Result<String, String> {
    project::read_chapter_version(&slug, &chapter_id, version)
        .map_err(|e| command_error("read_chapter_version", e))
}

#[tauri::command]
pub fn delete_chapter_version(slug: String, chapter_id: String, version: u32) -> Result<(), String> {
    project::delete_chapter_version(&slug, &chapter_id, version)
        .map_err(|e| command_error("delete_chapter_version", e))
}

#[tauri::command]
pub fn rollback_to_outline(slug: String) -> Result<NovelMeta, String> {
    project::snapshot_latest_drafts_as_v1(&slug)
        .map_err(|e| command_error("rollback_to_outline", e))?;
    workflow::set_phase_checked(&slug, "outline").map_err(|e| command_error("rollback_to_outline", e))
}

#[tauri::command]
pub fn get_workflow_session(
    slug: String,
    step: String,
    default_sub_step: String,
) -> Result<WorkflowSession, String> {
    if step == "title_pitch" {
        return novel_flow::ensure_title_pitch_session(&slug)
            .map_err(|e| command_error("get_workflow_session", e));
    }
    Ok(novel_flow::load_session(
        &slug,
        &step,
        &default_sub_step,
    ))
}

#[tauri::command]
pub fn read_project_file(slug: String, relative_path: String) -> Result<String, String> {
    project::read_text_file(&slug, &relative_path)
        .map_err(|e| command_error("read_project_file", e))
}

#[tauri::command]
pub fn read_chapter_preview(slug: String, chapter_id: String) -> Result<String, String> {
    project::read_chapter_preview(&slug, &chapter_id)
        .map_err(|e| command_error("read_chapter_preview", e))
}

#[tauri::command]
pub fn write_draft(req: WriteDraftRequest) -> Result<WriteDraftResult, String> {
    let filename = project::write_draft(&req.slug, &req.chapter_id, &req.content)
        .map_err(|e| command_error("write_draft", e))?;
    Ok(WriteDraftResult { filename })
}

#[derive(Deserialize)]
pub struct UpdateNovelMetaRequest {
    pub slug: String,
    #[serde(default)]
    pub title: Option<String>,
    #[serde(default)]
    pub pitch: Option<String>,
}

/// 更新书名/简介（不改变当前阶段），供正文阶段聊天指令调用。
#[tauri::command]
pub fn update_novel_meta(req: UpdateNovelMetaRequest) -> Result<NovelMeta, String> {
    let mut meta = project::get_meta(&req.slug).map_err(|e| command_error("update_novel_meta", e))?;
    if let Some(t) = req.title.as_deref() {
        let t = t.trim();
        if !t.is_empty() {
            meta.title = t.to_string();
            project::save_meta(&req.slug, &meta).map_err(|e| command_error("update_novel_meta", e))?;
        }
    }
    if let Some(p) = req.pitch.as_deref() {
        let p = p.trim();
        if !p.is_empty() {
            project::write_text_file(&req.slug, "intake/pitch.md", &format!("# 简介\n\n{p}\n"))
                .map_err(|e| command_error("update_novel_meta", e))?;
        }
    }
    project::get_meta(&req.slug).map_err(|e| command_error("update_novel_meta", e))
}

#[tauri::command]
pub fn update_chapter_meta(req: UpdateChapterMetaRequest) -> Result<(), String> {
    project::update_chapter_meta(
        &req.slug,
        &req.chapter_id,
        req.title.as_deref(),
        req.premise.as_deref(),
    )
    .map_err(|e| command_error("update_chapter_meta", e))
}

#[tauri::command]
pub fn export_novel(slug: String) -> Result<String, String> {
    project::export_full(&slug).map_err(|e| command_error("export_novel", e))
}

#[tauri::command]
pub fn list_role_skills() -> Vec<RoleInfo> {
    workflow::list_roles()
}

#[tauri::command]
pub fn list_model_presets() -> Result<Vec<ModelPreset>, String> {
    let text = std::fs::read_to_string(paths::presets_path())
        .map_err(|e| command_error("list_model_presets", e))?;
    let file: PresetsFile =
        serde_yaml::from_str(&text).map_err(|e| command_error("list_model_presets", e))?;
    Ok(file.presets)
}

#[tauri::command]
pub fn load_llm_config() -> Result<LlmConfig, String> {
    config::copy_example_if_missing().map_err(|e| command_error("load_llm_config", e))?;
    config::load().map_err(|e| command_error("load_llm_config", e))
}

#[tauri::command]
pub fn save_llm_config(cfg: LlmConfig) -> Result<(), String> {
    config::save(&cfg).map_err(|e| command_error("save_llm_config", e))
}

#[tauri::command]
pub fn set_api_key(ref_name: String, key: String) -> Result<(), String> {
    secrets::set_api_key(&ref_name, &key).map_err(|e| command_error("set_api_key", e))
}

#[tauri::command]
pub fn list_api_provider_presets() -> Result<Vec<ProviderPreset>, String> {
    Ok(provider_presets())
}

#[tauri::command]
pub fn list_api_keys() -> Result<Vec<ApiKeyEntry>, String> {
    config::copy_example_if_missing().map_err(|e| command_error("list_api_keys", e))?;
    list_api_key_entries().map_err(|e| command_error("list_api_keys", e))
}

/// 兼容旧接口：返回配置里所有 key 槽位状态
#[tauri::command]
pub fn list_api_key_status() -> Result<Vec<ApiKeyStatus>, String> {
    config::copy_example_if_missing().map_err(|e| command_error("list_api_key_status", e))?;
    let cfg = config::load().map_err(|e| command_error("list_api_key_status", e))?;
    let mut refs: Vec<String> = cfg
        .providers
        .values()
        .filter_map(|p| p.api_key_ref.clone())
        .filter(|r| r != "none")
        .collect();
    refs.sort();
    refs.dedup();
    Ok(refs
        .into_iter()
        .map(|ref_name| ApiKeyStatus {
            configured: secrets::get_api_key(&ref_name)
                .ok()
                .flatten()
                .is_some(),
            ref_name,
        })
        .collect())
}

#[tauri::command]
pub fn add_api_key(preset_id: String, key: String) -> Result<ApiKeyEntry, String> {
    let preset = preset_by_id(&preset_id).ok_or_else(|| format!("未知类型: {}", preset_id))?;
    let key = key.trim();
    if key.is_empty() {
        return Err("API Key 不能为空".into());
    }
    config::copy_example_if_missing().map_err(|e| command_error("add_api_key", e))?;
    let mut cfg = config::load().map_err(|e| command_error("add_api_key", e))?;
    ensure_provider(&mut cfg, &preset);
    config::save(&cfg).map_err(|e| command_error("add_api_key", e))?;
    secrets::set_api_key(&preset.id, key).map_err(|e| command_error("add_api_key", e))?;
    list_api_key_entries()
        .map_err(|e| command_error("add_api_key", e))?
        .into_iter()
        .find(|e| e.ref_name == preset.id)
        .ok_or_else(|| "保存后未找到条目".to_string())
}

#[tauri::command]
pub fn remove_api_key(ref_name: String) -> Result<(), String> {
    secrets::delete_api_key(&ref_name).map_err(|e| command_error("remove_api_key", e))
}

#[derive(Serialize)]
pub struct ProviderModelsResult {
    pub provider_id: String,
    pub models: Vec<String>,
    pub message: String,
}

#[tauri::command]
pub async fn fetch_provider_models(provider_id: String) -> Result<ProviderModelsResult, String> {
    let cfg = config::load().map_err(|e| command_error("fetch_provider_models", e))?;
    let provider = cfg
        .providers
        .get(&provider_id)
        .ok_or_else(|| format!("unknown provider: {}", provider_id))?
        .clone();
    let models = llm::list_provider_models(&provider)
        .await
        .map_err(|e| command_error("fetch_provider_models", e))?;
    let message = format!("已获取 {} 个可选模型", models.len());
    Ok(ProviderModelsResult {
        provider_id,
        models,
        message,
    })
}

#[derive(Deserialize)]
pub struct TestLlmProfileRequest {
    pub profile_name: String,
    pub provider_id: String,
    pub model: String,
}

#[tauri::command]
pub async fn test_llm_profile(req: TestLlmProfileRequest) -> Result<TestProviderResult, String> {
    const TEST_TIMEOUT_SECS: u64 = 10;
    let mut cfg = config::load().map_err(|e| command_error("test_llm_profile", e))?;
    cfg.defaults.timeout_secs = TEST_TIMEOUT_SECS;
    let mut profile = cfg
        .profiles
        .get(&req.profile_name)
        .cloned()
        .ok_or_else(|| format!("unknown profile: {}", req.profile_name))?;
    profile.provider_id = req.provider_id.clone();
    profile.model = req.model.clone();
    let provider = cfg
        .providers
        .get(&req.provider_id)
        .cloned()
        .ok_or_else(|| format!("unknown provider: {}", req.provider_id))?;

    let messages = vec![ChatMessage {
        role: "user".to_string(),
        content: "Reply with exactly: OK".to_string(),
    }];

    match llm::chat_for_profile(&cfg, &profile, &provider, messages).await {
        Ok(r) => Ok(TestProviderResult {
            ok: true,
            message: format!("model={} len={}", r.model, r.content.len()),
        }),
        Err(e) => Ok(TestProviderResult {
            ok: false,
            message: e.to_string(),
        }),
    }
}

#[tauri::command]
pub async fn test_provider(provider_id: String) -> Result<TestProviderResult, String> {
    let cfg = config::load().map_err(|e| command_error("test_provider", e))?;
    let provider = cfg
        .providers
        .get(&provider_id)
        .ok_or_else(|| format!("unknown provider: {}", provider_id))?
        .clone();
    let profile = cfg
        .profiles
        .values()
        .find(|p| p.provider_id == provider_id)
        .cloned()
        .or_else(|| {
            preset_by_id(&provider_id).map(|preset| config::Profile {
                provider_id: provider_id.clone(),
                model: preset.default_model.clone(),
                temperature: Some(0.5),
            })
        })
        .ok_or_else(|| format!("no profile for provider: {}", provider_id))?;

    let messages = vec![ChatMessage {
        role: "user".to_string(),
        content: "Reply with exactly: OK".to_string(),
    }];

    match llm::chat_for_profile(&cfg, &profile, &provider, messages).await {
        Ok(r) => Ok(TestProviderResult {
            ok: true,
            message: format!("model={} len={}", r.model, r.content.len()),
        }),
        Err(e) => Ok(TestProviderResult {
            ok: false,
            message: e.to_string(),
        }),
    }
}

fn build_messages(slug: Option<&str>, role: &str, req: &ChatRequest) -> Result<Vec<ChatMessage>, String> {
    let mut messages = req.messages.clone();
    if messages.iter().all(|m| m.role != "system") {
        let system = prompt::build_system_prompt(role, slug)
            .map_err(|e| command_error("build_messages", e))?;
        messages.insert(
            0,
            ChatMessage {
                role: "system".to_string(),
                content: system,
            },
        );
    }
    Ok(messages)
}

#[tauri::command]
pub async fn chat_completion(req: ChatRequest, slug: Option<String>) -> Result<ChatResponse, String> {
    let cfg = config::load().map_err(|e| command_error("chat_completion", e))?;
    let role = req.role_skill.as_deref().unwrap_or("novel-writer");
    let (profile, provider) =
        config::resolve_profile(&cfg, role).map_err(|e| command_error("chat_completion", e))?;
    let messages = build_messages(slug.as_deref(), role, &req)?;

    llm::chat_for_profile(&cfg, profile, provider, messages)
        .await
        .map_err(|e| command_error("chat_completion", e))
}

#[tauri::command]
pub async fn chat_completion_stream(
    app: AppHandle,
    req: ChatRequest,
    slug: Option<String>,
) -> Result<ChatResponse, String> {
    let cfg = config::load().map_err(|e| command_error("chat_completion_stream", e))?;
    let role = req.role_skill.as_deref().unwrap_or("novel-writer");
    let (profile, provider) = config::resolve_profile(&cfg, role)
        .map_err(|e| command_error("chat_completion_stream", e))?;
    let messages = build_messages(slug.as_deref(), role, &req)?;

    let result = llm::chat_stream_for_profile(
        &cfg,
        profile,
        provider,
        messages,
        None,
        |chunk| emit_stream(&app, chunk, false),
    )
    .await
    .map_err(|e| command_error("chat_completion_stream", e))?;

    emit_stream(&app, "", true);

    Ok(result)
}

#[tauri::command]
pub fn cancel_llm_request(cancel: State<LlmCancelState>) {
    cancel.cancel();
}

#[tauri::command]
pub async fn run_role_step(
    app: AppHandle,
    cancel: State<'_, LlmCancelState>,
    req: RunRoleStepRequest,
) -> Result<RunRoleStepResult, String> {
    cancel.reset();
    let cfg = config::load().map_err(|e| command_error("run_role_step", e))?;
    let (profile, provider) = config::resolve_profile(&cfg, &req.role_skill)
        .map_err(|e| command_error("run_role_step", e))?;

    let system = prompt::build_system_prompt(&req.role_skill, Some(&req.slug))
        .map_err(|e| command_error("run_role_step", e))?;
    let messages = vec![
        ChatMessage {
            role: "system".to_string(),
            content: system,
        },
        ChatMessage {
            role: "user".to_string(),
            content: req.user_message.clone(),
        },
    ];

    let atomic = cancel.atomic();
    let response = if req.stream {
        llm::chat_stream_for_profile(
            &cfg,
            profile,
            provider,
            messages,
            Some(atomic),
            |chunk| emit_stream(&app, chunk, false),
        )
        .await
    } else {
        llm::chat_for_profile(&cfg, profile, provider, messages).await
    }
    .map_err(|e| command_error("run_role_step", e))?;

    if req.stream {
        emit_stream(&app, "", true);
    }

    let phase_suggestion = workflow::suggest_next_action(&req.slug);

    Ok(RunRoleStepResult {
        content: response.content,
        model: response.model,
        role_skill: req.role_skill,
        phase_suggestion,
    })
}

#[tauri::command]
pub fn get_continuity_review(
    slug: String,
    chapter_id: String,
) -> Result<Option<ContinuityReview>, String> {
    continuity::load_review(&slug, &chapter_id)
        .map_err(|e| command_error("get_continuity_review", e))
}

#[tauri::command]
pub fn save_continuity_review(
    slug: String,
    chapter_id: String,
    assistant_content: String,
) -> Result<ContinuityReview, String> {
    continuity::save_review_from_assistant(&slug, &chapter_id, &assistant_content)
        .map_err(|e| command_error("save_continuity_review", e))
}

#[tauri::command]
pub fn list_guides() -> Result<Vec<GuideInfo>, String> {
    guides::list_guides().map_err(|e| command_error("list_guides", e))
}

#[tauri::command]
pub fn get_intake_script(guide_id: String) -> Result<IntakeScript, String> {
    intake::load_script(&guide_id).map_err(|e| command_error("get_intake_script", e))
}

#[tauri::command]
pub fn ensure_intake_novel(
    guide_id: String,
    slug: Option<String>,
) -> Result<EnsureIntakeResult, String> {
    intake::ensure_intake_novel(&guide_id, slug.as_deref())
        .map_err(|e| command_error("ensure_intake_novel", e))
}

#[derive(Deserialize)]
pub struct SaveIntakeProgressRequest {
    pub guide_id: String,
    pub slug: String,
    pub history: Vec<IntakeTurn>,
    pub phase: String,
    #[serde(default)]
    pub draft_input: String,
}

#[tauri::command]
pub fn save_intake_progress(req: SaveIntakeProgressRequest) -> Result<(), String> {
    intake::save_intake_progress(
        &req.guide_id,
        &req.slug,
        &req.history,
        &req.phase,
        &req.draft_input,
    )
    .map_err(|e| command_error("save_intake_progress", e))
}

#[tauri::command]
pub fn delete_novel(slug: String) -> Result<(), String> {
    project::delete_novel(&slug).map_err(|e| command_error("delete_novel", e))
}

#[tauri::command]
pub fn open_novel_folder(slug: String) -> Result<(), String> {
    project::open_novel_folder(&slug).map_err(|e| command_error("open_novel_folder", e))
}

#[tauri::command]
pub async fn intake_next_question(
    app: AppHandle,
    cancel: State<'_, LlmCancelState>,
    guide_id: String,
    history: Vec<IntakeTurn>,
    user_answer_count: usize,
    stream: Option<bool>,
) -> Result<String, String> {
    cancel.reset();
    let cfg = config::load().map_err(|e| command_error("intake_next_question", e))?;
    let stream = stream.unwrap_or(true);
    let q = if stream {
        intake::generate_next_question_stream(
            &cfg,
            &guide_id,
            &history,
            user_answer_count,
            Some(cancel.atomic()),
            |chunk| emit_stream(&app, chunk, false),
        )
        .await
    } else {
        intake::generate_next_question(&cfg, &guide_id, &history, user_answer_count).await
    }
    .map_err(|e| command_error("intake_next_question", e))?;
    if stream {
        emit_stream(&app, "", true);
    }
    Ok(q)
}

#[tauri::command]
pub async fn intake_swap_question(
    app: AppHandle,
    cancel: State<'_, LlmCancelState>,
    guide_id: String,
    history: Vec<IntakeTurn>,
    user_answer_count: usize,
    stream: Option<bool>,
) -> Result<String, String> {
    cancel.reset();
    let cfg = config::load().map_err(|e| command_error("intake_swap_question", e))?;
    let stream = stream.unwrap_or(true);
    let q = if stream {
        intake::swap_intake_question_stream(
            &cfg,
            &guide_id,
            &history,
            user_answer_count,
            Some(cancel.atomic()),
            |chunk| emit_stream(&app, chunk, false),
        )
        .await
    } else {
        intake::swap_intake_question(&cfg, &guide_id, &history, user_answer_count).await
    }
    .map_err(|e| command_error("intake_swap_question", e))?;
    if stream {
        emit_stream(&app, "", true);
    }
    Ok(q)
}

#[tauri::command]
pub async fn intake_check_readiness(
    guide_id: String,
    history: Vec<IntakeTurn>,
) -> Result<IntakeReadiness, String> {
    let cfg = config::load().map_err(|e| command_error("intake_check_readiness", e))?;
    intake::evaluate_intake_readiness(&cfg, &guide_id, &history)
        .await
        .map_err(|e| command_error("intake_check_readiness", e))
}

#[tauri::command]
pub async fn finalize_intake_settings(
    guide_id: String,
    history: Vec<IntakeTurn>,
) -> Result<IntakeSettings, String> {
    let cfg = config::load().map_err(|e| command_error("finalize_intake_settings", e))?;
    intake::synthesize_settings(&cfg, &guide_id, &history)
        .await
        .map_err(|e| command_error("finalize_intake_settings", e))
}

#[derive(Deserialize)]
pub struct FinalizeSettingsChatRequest {
    pub guide_id: String,
    pub slug: String,
    pub settings: IntakeSettings,
    pub history: Vec<IntakeTurn>,
}

#[tauri::command]
pub fn finalize_settings_chat(req: FinalizeSettingsChatRequest) -> Result<CreateNovelResult, String> {
    let slug = intake::finalize_settings_chat(
        &req.guide_id,
        &req.slug,
        &req.settings,
        &req.history,
    )
    .map_err(|e| command_error("finalize_settings_chat", e))?;
    let confirmed = intake::load_or_detect_intake_confirmed(&slug)
        .map_err(|e| command_error("finalize_settings_chat", e))?;
    novel_flow::seed_title_pitch_session(&slug, &confirmed)
        .map_err(|e| command_error("finalize_settings_chat", e))?;
    Ok(CreateNovelResult { slug })
}

#[tauri::command]
pub async fn workflow_chat(
    app: AppHandle,
    cancel: State<'_, LlmCancelState>,
    slug: String,
    step: String,
    default_sub_step: String,
    user_message: String,
    selected_title: String,
    stream: Option<bool>,
) -> Result<WorkflowChatResponse, String> {
    cancel.reset();
    let cfg = config::load().map_err(|e| command_error("workflow_chat", e))?;
    let stream = stream.unwrap_or(true);
    let res = novel_flow::workflow_chat(
        &cfg,
        &slug,
        &step,
        &default_sub_step,
        &user_message,
        &selected_title,
        Some(cancel.atomic()),
        stream,
        |chunk| emit_stream(&app, chunk, false),
    )
    .await
    .map_err(|e| command_error("workflow_chat", e))?;
    if stream {
        emit_stream(&app, "", true);
    }
    Ok(res)
}

#[tauri::command]
pub fn get_task_state(slug: String) -> Result<TaskState, String> {
    Ok(novel_flow::get_task_state(&slug))
}

#[tauri::command]
pub async fn auto_draft_chapter(
    app: AppHandle,
    cancel: State<'_, LlmCancelState>,
    slug: String,
    chapter_id: Option<String>,
    stream: Option<bool>,
) -> Result<AutoDraftResult, String> {
    cancel.reset();
    let cfg = config::load().map_err(|e| command_error("auto_draft_chapter", e))?;
    let stream = stream.unwrap_or(true);
    let res = novel_flow::auto_draft_chapter(
        &cfg,
        &slug,
        chapter_id,
        Some(cancel.atomic()),
        stream,
        |chunk| emit_stream(&app, chunk, false),
    )
    .await;
    // 无论成功/失败/取消，都要发送流结束事件，避免前端 busy 卡死。
    if stream {
        emit_stream(&app, "", true);
    }
    res.map_err(|e| command_error("auto_draft_chapter", e))
}

#[tauri::command]
pub async fn auto_draft_all(
    app: AppHandle,
    cancel: State<'_, LlmCancelState>,
    slug: String,
    stream: Option<bool>,
) -> Result<Vec<AutoDraftResult>, String> {
    cancel.reset();
    let cfg = config::load().map_err(|e| command_error("auto_draft_all", e))?;
    let stream = stream.unwrap_or(true);
    let mut results = Vec::new();
    // 内部循环：任何提前返回（取消/出错）后，统一在末尾补发流结束事件。
    let outcome: Result<(), String> = loop {
        if cancel.check().is_err() {
            break Err("自动连载已取消".into());
        }
        let chapters = match project::list_chapters(&slug) {
            Ok(c) => c,
            Err(e) => break Err(command_error("auto_draft_all", e)),
        };
        let next_empty = chapters
            .iter()
            .find(|c| {
                !project::chapter_has_content(&slug, &c.id)
                    .unwrap_or(false)
            })
            .map(|c| c.id.clone());
        let Some(next_id) = next_empty else {
            break Ok(());
        };
        match novel_flow::auto_draft_chapter(
            &cfg,
            &slug,
            Some(next_id),
            Some(cancel.atomic()),
            stream,
            |chunk| emit_stream(&app, chunk, false),
        )
        .await
        {
            Ok(one) => results.push(one),
            Err(e) => break Err(command_error("auto_draft_all", e)),
        }
    };
    if stream {
        emit_stream(&app, "", true);
    }
    novel_flow::refresh_task_state(&slug, "idle", None, "自动连载结束");
    outcome?;
    Ok(results)
}

#[derive(Deserialize)]
pub struct ApplyTitlePitchRequest {
    pub slug: String,
    pub title: String,
    pub pitch: String,
}

#[tauri::command]
pub fn apply_title_pitch(req: ApplyTitlePitchRequest) -> Result<NovelMeta, String> {
    novel_flow::apply_title_pitch(&req.slug, &req.title, &req.pitch)
        .map_err(|e| command_error("apply_title_pitch", e))
}

#[tauri::command]
pub async fn regenerate_chapter_structure(slug: String) -> Result<u32, String> {
    let cfg = config::load().map_err(|e| command_error("regenerate_chapter_structure", e))?;
    let count = novel_flow::regenerate_chapter_structure(&cfg, &slug)
        .await
        .map_err(|e| command_error("regenerate_chapter_structure", e))?;
    Ok(count as u32)
}

#[tauri::command]
pub async fn confirm_outline(slug: String) -> Result<NovelMeta, String> {
    let cfg = config::load().map_err(|e| command_error("confirm_outline", e))?;
    novel_flow::ensure_chapters_meet_target(&cfg, &slug)
        .await
        .map_err(|e| command_error("confirm_outline", e))?;
    novel_flow::confirm_outline(&slug).map_err(|e| command_error("confirm_outline", e))
}
