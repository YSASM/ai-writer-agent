import { invoke } from "@tauri-apps/api/core";
import type {
  ApiKeyEntry,
  ApiKeyStatus,
  ProviderPreset,
  AutoDraftResult,
  ChapterEntry,
  ChatMessage,
  ContinuityReview,
  DataRootInfo,
  DraftFileEntry,
  GuideInfo,
  IntakeSettings,
  IntakeScript,
  IntakeReadiness,
  IntakeTurn,
  WorkflowChatResponse,
  WorkflowSession,
  TaskState,
  LlmConfig,
  ProviderModelsResult,
  NovelMeta,
  NovelSummary,
  NovelWorkspace,
  RoleInfo,
} from "./types";

export const api = {
  logErrorMessage: (message: string) => invoke("log_error_message", { message }),
  logAction: (kind: string, detail: string) =>
    invoke("log_action", { kind, detail }),
  getDataRootInfo: () => invoke<DataRootInfo>("get_data_root_info"),
  setDataRoot: (path: string) => invoke<DataRootInfo>("set_data_root", { path }),
  listNovels: () => invoke<string[]>("list_novels"),
  listNovelSummaries: () => invoke<NovelSummary[]>("list_novel_summaries"),
  createNovel: (title: string, slug?: string) =>
    invoke<{ slug: string }>("create_novel", { req: { title, slug } }),
  getNovelMeta: (slug: string) => invoke<NovelMeta>("get_novel_meta", { slug }),
  getNovelWorkspace: (slug: string) =>
    invoke<NovelWorkspace>("get_novel_workspace", { slug }),
  advanceNovelPhase: (slug: string) =>
    invoke<NovelMeta>("advance_novel_phase", { slug }),
  listChapters: (slug: string) =>
    invoke<ChapterEntry[]>("list_chapters", { slug }),
  listChapterDrafts: (slug: string) =>
    invoke<DraftFileEntry[]>("list_chapter_drafts", { slug }),
  listChapterVersions: (slug: string, chapterId: string) =>
    invoke<DraftFileEntry[]>("list_chapter_versions", { slug, chapterId }),
  getWorkflowSession: (slug: string, step: string, defaultSubStep: string) =>
    invoke<WorkflowSession>("get_workflow_session", {
      slug,
      step,
      defaultSubStep,
    }),
  readProjectFile: (slug: string, relativePath: string) =>
    invoke<string>("read_project_file", { slug, relativePath }),
  writeProjectFile: (slug: string, relativePath: string, content: string) =>
    invoke("write_project_file", { slug, relativePath, content }),
  readTaskLog: (slug: string) => invoke<string>("read_task_log", { slug }),
  getTaskState: (slug: string) => invoke<TaskState>("get_task_state", { slug }),
  readChapterPreview: (slug: string, chapterId: string) =>
    invoke<string>("read_chapter_preview", { slug, chapterId }),
  readChapterVersion: (slug: string, chapterId: string, version: number) =>
    invoke<string>("read_chapter_version", { slug, chapterId, version }),
  writeDraft: (slug: string, chapterId: string, content: string) =>
    invoke<{ filename: string }>("write_draft", {
      req: { slug, chapter_id: chapterId, content },
    }),
  updateChapterMeta: (
    slug: string,
    chapterId: string,
    title?: string,
    premise?: string,
  ) =>
    invoke("update_chapter_meta", {
      req: { slug, chapter_id: chapterId, title, premise },
    }),
  updateNovelMeta: (
    slug: string,
    opts: { title?: string; pitch?: string },
  ) =>
    invoke<NovelMeta>("update_novel_meta", {
      req: { slug, title: opts.title, pitch: opts.pitch },
    }),
  deleteChapterVersion: (slug: string, chapterId: string, version: number) =>
    invoke("delete_chapter_version", { slug, chapterId, version }),
  rollbackToOutline: (slug: string) =>
    invoke<NovelMeta>("rollback_to_outline", { slug }),
  exportNovel: (slug: string) => invoke<string>("export_novel", { slug }),
  getContinuityReview: (slug: string, chapterId: string) =>
    invoke<ContinuityReview | null>("get_continuity_review", { slug, chapterId }),
  saveContinuityReview: (
    slug: string,
    chapterId: string,
    assistantContent: string,
  ) =>
    invoke<ContinuityReview>("save_continuity_review", {
      slug,
      chapterId,
      assistantContent,
    }),
  listRoleSkills: () => invoke<RoleInfo[]>("list_role_skills"),
  loadLlmConfig: () => invoke<LlmConfig>("load_llm_config"),
  saveLlmConfig: (cfg: LlmConfig) => invoke("save_llm_config", { cfg }),
  setApiKey: (refName: string, key: string) =>
    invoke("set_api_key", { refName, key }),
  listApiProviderPresets: () =>
    invoke<ProviderPreset[]>("list_api_provider_presets"),
  listApiKeys: () => invoke<ApiKeyEntry[]>("list_api_keys"),
  addApiKey: (presetId: string, key: string) =>
    invoke<ApiKeyEntry>("add_api_key", { presetId, key }),
  removeApiKey: (refName: string) => invoke("remove_api_key", { refName }),
  listApiKeyStatus: () => invoke<ApiKeyStatus[]>("list_api_key_status"),
  fetchProviderModels: (providerId: string) =>
    invoke<ProviderModelsResult>("fetch_provider_models", { providerId }),
  testLlmProfile: (profileName: string, providerId: string, model: string) =>
    invoke<{ ok: boolean; message: string }>("test_llm_profile", {
      req: { profile_name: profileName, provider_id: providerId, model },
    }),
  testProvider: (providerId: string) =>
    invoke<{ ok: boolean; message: string }>("test_provider", { providerId }),
  cancelLlmRequest: () => invoke("cancel_llm_request"),
  runRoleStep: (
    slug: string,
    roleSkill: string,
    userMessage: string,
    stream = true,
  ) =>
    invoke<{
      content: string;
      model: string;
      role_skill: string;
      phase_suggestion?: string | null;
    }>("run_role_step", {
      req: {
        slug,
        role_skill: roleSkill,
        user_message: userMessage,
        stream,
      },
    }),
  chatCompletion: (
    messages: ChatMessage[],
    roleSkill: string,
    slug?: string,
  ) =>
    invoke<{ content: string; model: string }>("chat_completion", {
      req: { messages, role_skill: roleSkill },
      slug: slug ?? null,
    }),

  listGuides: () => invoke<GuideInfo[]>("list_guides"),

  deleteNovel: (slug: string) => invoke("delete_novel", { slug }),
  openNovelFolder: (slug: string) => invoke("open_novel_folder", { slug }),
  getIntakeScript: (guideId: string) =>
    invoke<IntakeScript>("get_intake_script", { guideId }),
  ensureIntakeNovel: (guideId: string, slug?: string) =>
    invoke<import("./types").EnsureIntakeResult>("ensure_intake_novel", {
      guideId,
      slug: slug ?? null,
    }),
  saveIntakeProgress: (
    guideId: string,
    slug: string,
    history: IntakeTurn[],
    phase: string,
    draftInput = "",
  ) =>
    invoke("save_intake_progress", {
      req: {
        guide_id: guideId,
        slug,
        history,
        phase,
        draft_input: draftInput,
      },
    }),
  intakeNextQuestion: (
    guideId: string,
    history: IntakeTurn[],
    userAnswerCount: number,
    stream = true,
  ) =>
    invoke<string>("intake_next_question", {
      guideId,
      history,
      userAnswerCount,
      stream,
    }),
  intakeSwapQuestion: (
    guideId: string,
    history: IntakeTurn[],
    userAnswerCount: number,
    stream = true,
  ) =>
    invoke<string>("intake_swap_question", {
      guideId,
      history,
      userAnswerCount,
      stream,
    }),
  intakeCheckReadiness: (guideId: string, history: IntakeTurn[]) =>
    invoke<IntakeReadiness>("intake_check_readiness", { guideId, history }),
  finalizeIntakeSettings: (guideId: string, history: IntakeTurn[]) =>
    invoke<IntakeSettings>("finalize_intake_settings", { guideId, history }),
  finalizeSettingsChat: (
    guideId: string,
    slug: string,
    settings: IntakeSettings,
    history: IntakeTurn[],
  ) =>
    invoke<{ slug: string }>("finalize_settings_chat", {
      req: { guide_id: guideId, slug, settings, history },
    }),
  workflowChat: (
    slug: string,
    step: string,
    defaultSubStep: string,
    userMessage: string,
    selectedTitle: string,
    stream = true,
  ) =>
    invoke<WorkflowChatResponse>("workflow_chat", {
      slug,
      step,
      defaultSubStep,
      userMessage,
      selectedTitle,
      stream,
    }),
  applyTitlePitch: (slug: string, title: string, pitch: string) =>
    invoke<NovelMeta>("apply_title_pitch", {
      req: { slug, title, pitch },
    }),
  confirmOutline: (slug: string) =>
    invoke<NovelMeta>("confirm_outline", { slug }),
  regenerateChapterStructure: (slug: string) =>
    invoke<number>("regenerate_chapter_structure", { slug }),
  autoDraftChapter: (slug: string, chapterId?: string, stream = true) =>
    invoke<AutoDraftResult>("auto_draft_chapter", {
      slug,
      chapterId: chapterId ?? null,
      stream,
    }),
  autoDraftAll: (slug: string, stream = true) =>
    invoke<AutoDraftResult[]>("auto_draft_all", { slug, stream }),
};
