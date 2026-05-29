import { FormEvent, useCallback, useEffect, useState } from "react";
import ReactMarkdown from "react-markdown";
import TavernActionButton, {
  type TavernActionVariant,
} from "./TavernActionButton";
import GuideBrainOverloadRetry from "./GuideBrainOverloadRetry";
import ThinkingIndicator from "./ThinkingIndicator";
import { useToast } from "../context/ToastContext";
import { useChatStream } from "../hooks/useChatStream";
import { useLazyMessageWindow } from "../hooks/useLazyMessageWindow";
import { api } from "../lib/api";
import type { ChapterEntry, GuideInfo, WorkflowSession } from "../lib/types";

// 与后端 novel_flow::PHASE_MARK_CHAPTERS 保持一致
const PHASE_MARK_CHAPTERS = "\u241E__PHASE_CHAPTERS__\u241E";

function groupChaptersByVolume(chapters: ChapterEntry[]) {
  const map = new Map<string, ChapterEntry[]>();
  for (const ch of chapters) {
    const vol = ch.volume?.trim() || "未分卷";
    if (!map.has(vol)) map.set(vol, []);
    map.get(vol)!.push(ch);
  }
  return [...map.entries()];
}

interface Props {
  slug: string;
  guide: GuideInfo | null;
  step: string;
  initialSubStep: string;
  stageTitle: string;
  stageHint: string;
  onComplete: () => void;
  completeLabel: string;
  showArtifact?: boolean;
  artifactPath?: string;
  onConfirmStep?: () => Promise<void>;
  confirmAction?: TavernActionVariant;
  confirmStepLabel?: string;
}

export default function WorkflowChatStage({
  slug,
  guide,
  step,
  initialSubStep,
  stageTitle,
  stageHint,
  onComplete,
  completeLabel: _completeLabel,
  showArtifact = false,
  artifactPath,
  onConfirmStep,
  confirmAction = "cheers",
  confirmStepLabel,
}: Props) {
  const guideName = guide?.name ?? "引路人";
  const toast = useToast();
  const isWritingStep = step === "outline" || step === "structure";
  const [subStep, setSubStep] = useState(initialSubStep);
  const [history, setHistory] = useState<WorkflowSession["history"]>([]);
  const [input, setInput] = useState("");
  const [customValue, setCustomValue] = useState("");
  const [selectedTitle, setSelectedTitle] = useState("");
  const [confirmedPitch, setConfirmedPitch] = useState("");
  const [titleSkipped, setTitleSkipped] = useState(false);
  const [options, setOptions] = useState<string[]>([]);
  const [artifact, setArtifact] = useState("");
  const [chapters, setChapters] = useState<ChapterEntry[]>([]);
  const [outlineGenPhase, setOutlineGenPhase] = useState<"outline" | "chapters">(
    "outline",
  );
  const [busy, setBusy] = useState(false);
  const [ready, setReady] = useState(false);
  const [pending, setPending] = useState("");
  const [workflowRetry, setWorkflowRetry] = useState<{
    userMsg: string;
    title: string;
    useStream: boolean;
    silent: boolean;
  } | null>(null);
  const visibleHistory = history.filter((t) => !isWritingStep || t.role === "你");
  const {
    scrollRef,
    followLatest,
    renderStart,
    renderedItems: renderedHistory,
    onScroll: onHistoryScroll,
    scrollToBottom,
  } = useLazyMessageWindow(
    visibleHistory,
    [pending, busy, subStep, isWritingStep],
    80,
  );

  const finishStream = useCallback(() => {
    setBusy(false);
    setPending("");
  }, []);

  const appendPending = useCallback((chunk: string) => {
    // 后端在进入“生成章节”阶段时会推送该标记。
    if (chunk.includes(PHASE_MARK_CHAPTERS)) {
      setOutlineGenPhase("chapters");
      const cleaned = chunk.split(PHASE_MARK_CHAPTERS).join("");
      if (cleaned) setPending((p) => p + cleaned);
      return;
    }
    setPending((p) => p + chunk);
  }, []);

  useChatStream(appendPending, finishStream);

  const loadArtifact = useCallback(async () => {
    if (!showArtifact || !artifactPath) return;
    const text = await api.readProjectFile(slug, artifactPath);
    setArtifact(text);
  }, [slug, showArtifact, artifactPath]);

  const loadChapters = useCallback(async () => {
    if (step !== "outline") return;
    try {
      const list = await api.listChapters(slug);
      setChapters(list);
    } catch {
      /* 章表尚未生成时忽略 */
    }
  }, [slug, step]);

  const applySession = useCallback(
    (session: WorkflowSession, optionsFromResponse?: string[]) => {
      setSubStep(session.sub_step || initialSubStep);
      setHistory(session.history);
      setTitleSkipped(Boolean(session.title_skipped));
      if (session.confirmed_pitch) {
        setConfirmedPitch(session.confirmed_pitch);
      }
      if (session.selected_title) {
        setSelectedTitle(session.selected_title);
        setCustomValue(session.selected_title);
      }
      const fromResponse =
        optionsFromResponse && optionsFromResponse.length > 0
          ? optionsFromResponse
          : undefined;
      const fromSession =
        session.last_options && session.last_options.length > 0
          ? session.last_options
          : undefined;
      if (step === "title_pitch") {
        setOptions(fromResponse ?? fromSession ?? []);
      } else {
        setOptions([]);
      }
    },
    [initialSubStep, step],
  );

  const runWorkflow = useCallback(
    async (userMsg: string, title: string, useStream = true, silent = false) => {
      if (!silent) {
        setBusy(true);
        setPending("");
        setWorkflowRetry(null);
        setOutlineGenPhase("outline");
      }
      try {
        const res = await api.workflowChat(
          slug,
          step,
          initialSubStep,
          userMsg,
          title,
          useStream,
        );
        if (!silent) {
          setPending("");
        }
        applySession(res.session, res.options ?? []);
        if (res.artifact) setArtifact(res.artifact);
        else if (showArtifact) await loadArtifact();
        await loadChapters();
        if (!useStream && !silent) setBusy(false);
        if (!silent) setWorkflowRetry(null);
        return res;
      } catch (err) {
        if (!silent) {
          toast.error(String(err));
          setPending("");
          setBusy(false);
          setWorkflowRetry({ userMsg, title, useStream, silent });
        }
        return null;
      }
    },
    [slug, step, initialSubStep, applySession, showArtifact, loadArtifact, loadChapters],
  );

  const callWorkflow = useCallback(
    async (userMsg: string, title: string) => {
      await runWorkflow(userMsg, title, true);
    },
    [runWorkflow],
  );

  useEffect(() => {
    let cancelled = false;
    (async () => {
      try {
        const session = await api.getWorkflowSession(slug, step, initialSubStep);
        if (cancelled) return;
        applySession(session);
        if (showArtifact) await loadArtifact();
        await loadChapters();
        if (!cancelled) setReady(true);
        const sub = session.sub_step || initialSubStep;
        if (sub === "complete") {
          return;
        }
        const needsTitleOptions =
          step === "title_pitch" &&
          sub === "titles" &&
          !session.title_skipped &&
          (session.last_options?.length ?? 0) === 0;
        const needsPitchOptions =
          step === "title_pitch" &&
          sub === "pitch" &&
          (session.last_options?.length ?? 0) === 0;
        if (session.history.length === 0 || needsTitleOptions || needsPitchOptions) {
          // 候选生成需要可见提示，避免“静默无反馈”。
          void runWorkflow("", session.selected_title, false, false);
        }
      } catch (err) {
        toast.error(String(err));
      } finally {
        if (!cancelled) setReady(true);
      }
    })();
    return () => {
      cancelled = true;
    };
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [slug, step, initialSubStep]);

  async function submitChat(e: FormEvent) {
    e.preventDefault();
    const text = input.trim();
    if (!text || busy) return;
    setInput("");
    await callWorkflow(text, selectedTitle || customValue.trim());
  }

  async function finishTitlePitch(title: string, pitch: string) {
    setBusy(true);
    try {
      await api.applyTitlePitch(slug, title, pitch);
      onComplete();
    } catch (err) {
      toast.error(String(err));
    } finally {
      setBusy(false);
    }
  }

  async function pickOption(opt: string) {
    if (busy) return;
    if (step === "title_pitch" && subStep === "titles") {
      setSelectedTitle(opt);
      setCustomValue(opt);
      return;
    }
    if (step === "title_pitch" && subStep === "pitch") {
      setConfirmedPitch(opt);
      setInput(opt);
      return;
    }
    await callWorkflow(opt, selectedTitle || customValue.trim());
  }

  async function skipTitleChoice() {
    if (busy) return;
    const res = await runWorkflow(
      "__skip_title__",
      (selectedTitle || customValue).trim(),
      false,
      true,
    );
    if (res?.sub_step === "pitch" && (res.options?.length ?? 0) === 0) {
      await runWorkflow("", (selectedTitle || customValue).trim(), false, false);
    }
  }

  async function continueWithTitleChoice() {
    if (busy) return;
    const title = (selectedTitle || customValue).trim();
    if (!title) return;
    setSelectedTitle(title);
    const res = await runWorkflow("__select_title__", title, false, true);
    if (res?.sub_step === "pitch" && (res.options?.length ?? 0) === 0) {
      await runWorkflow("", title, false, false);
    }
  }

  async function skipPitchChoice() {
    if (busy) return;
    await finishTitlePitch(selectedTitle || customValue.trim(), "");
  }

  async function applyCustomTitlePitch() {
    const title = selectedTitle || customValue.trim();
    const pitch = input.trim() || confirmedPitch.trim();
    if (!pitch) {
      toast.info("请填写简介");
      return;
    }
    await finishTitlePitch(title, pitch);
  }

  async function handleConfirmStep() {
    if (!onConfirmStep) return;
    setBusy(true);
    try {
      await onConfirmStep();
      onComplete();
    } catch (err) {
      toast.error(String(err));
    } finally {
      setBusy(false);
    }
  }

  async function retryWorkflow() {
    if (!workflowRetry || busy) return;
    const r = workflowRetry;
    await runWorkflow(r.userMsg, r.title, r.useStream, r.silent);
  }

  if (!ready) {
    return <ThinkingIndicator text="加载对话记录…" />;
  }

  return (
    <div className="workflow-stage">
      <div className="card tavern-panel workflow-stage-header">
        <h3>{stageTitle}</h3>
        <p className="muted">{stageHint}</p>
      </div>
      <div
        className={`workflow-stage-body ${
          showArtifact && (artifact || chapters.length > 0)
            ? "with-artifact"
            : "no-artifact"
        }`}
      >
        {showArtifact && (artifact || chapters.length > 0) && (
          <div className="workflow-side">
            {artifact && (
              <aside className="card tavern-panel workflow-artifact">
                <h4>当前稿</h4>
                <div className="artifact-markdown">
                  <ReactMarkdown>{artifact.slice(0, 12000)}</ReactMarkdown>
                </div>
              </aside>
            )}
            {chapters.length > 0 && (
              <aside className="card tavern-panel workflow-chapters">
                <h4>章节（{chapters.length} 章）</h4>
                <div className="workflow-chapters-list">
                  {groupChaptersByVolume(chapters).map(([vol, items]) => (
                    <div key={vol} className="workflow-volume-group">
                      <h5 className="workflow-volume-label">{vol}</h5>
                      <ul>
                        {items.map((ch) => (
                          <li key={ch.id}>
                            <span className="workflow-ch-id">{ch.id}</span>
                            <span className="workflow-ch-title">
                              {ch.title || "未命名"}
                            </span>
                          </li>
                        ))}
                      </ul>
                    </div>
                  ))}
                </div>
              </aside>
            )}
          </div>
        )}
        <div className="card tavern-panel workflow-chat">
          <div className="chat-messages" ref={scrollRef} onScroll={onHistoryScroll}>
            {renderStart > 0 && <p className="muted">向上滚动加载更早记录…</p>}
            {renderedHistory.map((t, i) => (
              <div
                key={`${renderStart + i}-${t.role}`}
                className={`msg msg-${t.role === "你" ? "user" : "guide"}`}
              >
                <strong>{t.role === "引路人" ? guideName : t.role}</strong>
                <pre>{t.content}</pre>
              </div>
            ))}
            {pending && !isWritingStep && followLatest && (
              <div className="msg msg-guide">
                <strong>{guideName}</strong>
                <pre>{pending}</pre>
              </div>
            )}
            {busy && (!pending || isWritingStep) && followLatest && (
              <ThinkingIndicator
                text={
                  isWritingStep
                    ? outlineGenPhase === "chapters"
                      ? `${guideName}正在按分卷生成章节`
                      : `${guideName}正在编写大纲`
                    : step === "title_pitch" && subStep === "titles"
                    ? `${guideName}在琢磨书名`
                    : `${guideName}在想`
                }
              />
            )}
            {workflowRetry && !busy && !pending && (
              <GuideBrainOverloadRetry
                guideName={guideName}
                onRetry={() => void retryWorkflow()}
              />
            )}
          </div>
          {!followLatest && (
            <div className="chat-scroll-actions">
              <button type="button" className="secondary" onClick={scrollToBottom}>
                回到底部
              </button>
            </div>
          )}
          {step === "title_pitch" && selectedTitle && subStep !== "titles" && (
            <p className="workflow-confirmed-title muted">
              已选书名：<strong>{selectedTitle}</strong>
              {titleSkipped && "（第一阶段已确定，已跳过书名环节）"}
            </p>
          )}
          {step === "title_pitch" && options.length > 0 && (
            <div className="workflow-options">
              <p className="workflow-options-label muted">
                {subStep === "titles" ? "点选书名" : "点选简介"}
              </p>
              {options.map((opt, i) => (
                <button
                  key={i}
                  type="button"
                  className="option-chip"
                  onClick={() => pickOption(opt)}
                  disabled={busy}
                >
                  {opt.length > 120 ? `${opt.slice(0, 120)}…` : opt}
                </button>
              ))}
            </div>
          )}
          {step === "title_pitch" && subStep === "titles" && !titleSkipped && (
            <div className="workflow-custom">
              <input
                type="text"
                placeholder="或输入自定义书名"
                value={customValue}
                onChange={(e) => setCustomValue(e.target.value)}
                disabled={busy}
              />
            </div>
          )}
          {step === "title_pitch" && subStep === "complete" && (
            <div className="workflow-custom">
              {confirmedPitch && (
                <pre className="confirmed-pitch-preview">{confirmedPitch}</pre>
              )}
              <TavernActionButton
                variant="cheers"
                className="intake-cheers-btn"
                disabled={busy}
                onClick={() =>
                  void finishTitlePitch(
                    selectedTitle || customValue.trim(),
                    confirmedPitch,
                  )
                }
              >
                猛喝一口
              </TavernActionButton>
            </div>
          )}
          {step === "title_pitch" && subStep === "pitch" && (
            <div className="workflow-custom">
              <p className="muted">或在上方输入框写好简介后点「使用自定义简介」</p>
            </div>
          )}
          <form className="chat-input" onSubmit={submitChat}>
            <textarea
              rows={3}
              value={input}
              onChange={(e) => setInput(e.target.value)}
              placeholder="继续聊、提修改意见，或说明你的想法…"
              disabled={busy || subStep === "complete"}
            />
            <div className="workflow-chat-input-actions">
              <button
                type="submit"
                disabled={busy || !input.trim() || subStep === "complete"}
              >
                小酌一杯
              </button>
              {step === "title_pitch" && subStep === "titles" && !titleSkipped && (
                <>
                  <TavernActionButton
                    variant="cheers"
                    disabled={busy || !customValue.trim()}
                    onClick={() => void continueWithTitleChoice()}
                  >
                    猛喝一口
                  </TavernActionButton>
                  <button
                    type="button"
                    className="secondary"
                    disabled={busy}
                    onClick={() => void skipTitleChoice()}
                  >
                    倒掉
                  </button>
                </>
              )}
              {(step === "outline" || step === "structure") && onConfirmStep && (
                <TavernActionButton
                  variant={confirmAction}
                  onClick={() => void handleConfirmStep()}
                  disabled={busy}
                >
                  {confirmStepLabel ??
                    (confirmAction === "dreamwalk" ? "开始梦游" : "猛喝一口")}
                </TavernActionButton>
              )}
              {step === "title_pitch" && subStep === "pitch" && (
                <>
                  <TavernActionButton
                    variant="cheers"
                    className="secondary"
                    disabled={busy || !input.trim()}
                    onClick={() => void applyCustomTitlePitch()}
                  >
                    猛喝一口
                  </TavernActionButton>
                  <button
                    type="button"
                    className="secondary"
                    disabled={busy}
                    onClick={() => void skipPitchChoice()}
                  >
                    倒掉
                  </button>
                </>
              )}
            </div>
          </form>
        </div>
      </div>
    </div>
  );
}
