export interface NovelMeta {
  title: string;
  slug: string;
  genre: string;
  pov: string;
  tone: string;
  target_chapters: number;
  words_per_chapter: number;
  language: string;
  phase: string;
  guide_id?: string | null;
}

export interface NovelSummary {
  slug: string;
  title: string;
  phase: string;
  genre: string;
  guide_id?: string | null;
}

export interface PhaseStep {
  id: string;
  label: string;
  hint: string;
}

export interface PhasePlan {
  phase: string;
  label: string;
  hint: string;
  suggested_roles: string[];
  steps: PhaseStep[];
  next_phase: string | null;
}

export interface NovelWorkspace {
  meta: NovelMeta;
  guide: GuideInfo | null;
  phase_plan: PhasePlan;
  pitch_excerpt: string;
}

export interface DataRootInfo {
  current_root: string;
  default_root: string;
  using_default: boolean;
}

export interface ChapterEntry {
  id: string;
  title: string;
  volume?: string;
  pov: string;
  premise: string;
  status: string;
}

export interface DraftFileEntry {
  chapter_id: string;
  filename: string;
  version: number;
}

export interface WorkflowSession {
  sub_step: string;
  history: { role: string; content: string }[];
  selected_title: string;
  last_options?: string[];
  title_skipped?: boolean;
  pitch_skipped?: boolean;
  confirmed_pitch?: string;
}

export interface AutoDraftResult {
  chapter_id: string;
  chapter_title: string;
  filename: string;
  content_preview: string;
  done: boolean;
  message: string;
}

export interface TaskState {
  status: string;
  current_chapter_id?: string | null;
  total_chapters: number;
  drafted_count: number;
  pending_count: number;
  queue_len: number;
  last_message: string;
}

export interface IntakeDraftSession {
  slug: string;
  history: { role: string; content: string }[];
  phase: string;
}

export interface EnsureIntakeResult {
  slug: string;
  title: string;
  history: { role: string; content: string }[];
  phase: string;
  draft_input?: string;
  created: boolean;
}

export interface RoleInfo {
  id: string;
  label: string;
  profile: string;
}

export interface ContinuityIssue {
  severity: string;
  category: string;
  location: string;
  description: string;
  suggestion: string;
}

export interface ContinuityReview {
  chapter_id: string;
  draft_version: string;
  passed: boolean;
  issues: ContinuityIssue[];
  summary: string;
}

/** 酒馆引导者（文风 persona） */
export interface GuideInfo {
  id: string;
  name: string;
  species: string;
  title: string;
  style_label: string;
  style_hint: string;
  opening: string;
  portrait: string;
  portrait_fallback: string;
  accent: string;
  universal?: boolean;
}

export interface ChatMessage {
  role: "user" | "assistant" | "system";
  content: string;
}

export interface LlmProfile {
  provider_id: string;
  model: string;
  temperature?: number;
}

export interface LlmProvider {
  kind: string;
  base_url?: string;
  api_key_ref?: string;
}

export interface ProviderModelsResult {
  provider_id: string;
  models: string[];
  message: string;
}

export interface LlmConfig {
  defaults: {
    temperature: number;
    max_tokens: number;
    timeout_secs: number;
  };
  roles: Record<string, string>;
  profiles: Record<string, LlmProfile>;
  providers: Record<string, LlmProvider>;
}

export interface ApiKeyStatus {
  ref_name: string;
  configured: boolean;
}

export interface ProviderPreset {
  id: string;
  label: string;
  kind: string;
  base_url: string;
  default_model: string;
}

export interface ApiKeyEntry {
  ref_name: string;
  label: string;
  provider_id: string;
  kind: string;
  base_url: string;
  configured: boolean;
}

export interface ChatStreamEvent {
  chunk: string;
  done: boolean;
}

/** 建书引导 */
export interface IntakeScript {
  opening: string;
  first_question: string;
}

export interface IntakeTurn {
  role: string;
  content: string;
}

export interface IntakeSettings {
  working_title: string;
  slug: string;
  genre: string;
  pov: string;
  tone: string;
  target_chapters: number;
  words_per_chapter: number;
  pitch_draft: string;
  author_note: string;
  world_md: string;
  characters_md: string;
  story_notes: string;
}

export interface IntakeReadiness {
  ready: boolean;
  reason: string;
}

export interface WorkflowTurn {
  role: string;
  content: string;
}

export interface WorkflowChatResponse {
  message: string;
  options: string[];
  sub_step: string;
  artifact?: string | null;
  session: WorkflowSession;
}
