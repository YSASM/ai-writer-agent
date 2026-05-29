import { FormEvent, useCallback, useEffect, useMemo, useRef, useState } from "react";
import ContinuityBadge from "./ContinuityBadge";
import GuideBrainOverloadRetry from "./GuideBrainOverloadRetry";
import ThinkingIndicator from "./ThinkingIndicator";
import { useToast } from "../context/ToastContext";
import { useChatStream } from "../hooks/useChatStream";
import { api } from "../lib/api";
import type { ChapterEntry, DraftFileEntry, GuideInfo, TaskState } from "../lib/types";

interface Props {
  slug: string;
  guide: GuideInfo | null;
  phase: "drafting" | "review" | "done";
}

interface LogLine {
  role: string;
  content: string;
}

function groupByVolume(chapters: ChapterEntry[]) {
  const map = new Map<string, ChapterEntry[]>();
  for (const ch of chapters) {
    const vol = ch.volume?.trim() || "未分卷";
    if (!map.has(vol)) map.set(vol, []);
    map.get(vol)!.push(ch);
  }
  return [...map.entries()];
}

export default function DraftingWorkspace({ slug, guide, phase }: Props) {
  const PAGE_SIZE = 80;
  const guideName = guide?.name ?? "引路人";
  const toast = useToast();
  const isReview = phase === "review" || phase === "done";
  const [chapters, setChapters] = useState<ChapterEntry[]>([]);
  const [draftFiles, setDraftFiles] = useState<DraftFileEntry[]>([]);
  const [logs, setLogs] = useState<LogLine[]>([]);
  const [input, setInput] = useState("");
  const [queue, setQueue] = useState<string[]>([]);
  const [busy, setBusy] = useState(false);
  const [autoRunning, setAutoRunning] = useState(false);
  const [editingId, setEditingId] = useState<string | null>(null);
  const [editingTitle, setEditingTitle] = useState("");
  const [editContent, setEditContent] = useState("");
  const [saving, setSaving] = useState(false);
  const [selectedChapter, setSelectedChapter] = useState<string>();
  const [continuityTick, setContinuityTick] = useState(0);
  const [taskState, setTaskState] = useState<TaskState | null>(null);
  const [phaseSuggestion, setPhaseSuggestion] = useState<string | null>(null);
  const [pending, setPending] = useState("");
  const [autoDraftDone, setAutoDraftDone] = useState("");
  const [generatedChars, setGeneratedChars] = useState(0);
  const [failedMessage, setFailedMessage] = useState<{
    text: string;
    chapterOverride?: string;
  } | null>(null);
  const [autoRetry, setAutoRetry] = useState<
    | { kind: "single" }
    | { kind: "all" }
    | { kind: "targets"; ids: string[] }
    | null
  >(null);
  const [followLatest, setFollowLatest] = useState(true);
  const [freezeAtLogCount, setFreezeAtLogCount] = useState<number | null>(null);
  const [historyPages, setHistoryPages] = useState(1);
  const editorOpenGen = useRef(0);
  const requestGen = useRef(0);
  const streamGen = useRef(0);
  const autoRunningRef = useRef(false);
  const busyRef = useRef(false);
  const followLatestRef = useRef(true);
  const logScrollRef = useRef<HTMLDivElement | null>(null);

  const finishStream = useCallback(() => {
    if (requestGen.current === streamGen.current) {
      setBusy(false);
      setPending("");
    }
  }, []);

  const appendPending = useCallback((chunk: string) => {
    if (!chunk) return;
    // 刷新后若仍有流在推送，强制进入 busy 态，确保“短暂清醒”按钮可见。
    if (!busyRef.current) {
      setBusy(true);
    }
    // 自动起草阶段不展示正文流式中间态，避免乱码/重复分片干扰。
    if (autoRunningRef.current) {
      setGeneratedChars((n) => n + chunk.length);
      return;
    }
    // 用户在看历史时不推送新流式内容到可视区。
    if (!followLatestRef.current) return;
    setPending((p) => p + chunk);
  }, []);

  useChatStream(appendPending, finishStream);

  const refreshSidebar = useCallback(() => {
    api.listChapters(slug).then(setChapters).catch(console.error);
    api.listChapterDrafts(slug).then(setDraftFiles).catch(console.error);
  }, [slug]);

  const loadTaskState = useCallback(() => {
    api.getTaskState(slug).then(setTaskState).catch(console.error);
  }, [slug]);

  useEffect(() => {
    refreshSidebar();
    loadTaskState();
    api.readTaskLog(slug).then((text) => {
      if (!text.trim()) return;
      const lines = text
        .split("\n")
        .filter((l) => l.startsWith("- "))
        .map((l) => ({ role: "任务", content: l.slice(2) }));
      setLogs(lines);
    });
  }, [slug, refreshSidebar, loadTaskState]);

  useEffect(() => {
    autoRunningRef.current = autoRunning;
  }, [autoRunning]);

  useEffect(() => {
    busyRef.current = busy;
  }, [busy]);

  useEffect(() => {
    followLatestRef.current = followLatest;
  }, [followLatest]);

  useEffect(() => {
    if (!followLatest) return;
    const el = logScrollRef.current;
    if (!el) return;
    el.scrollTop = el.scrollHeight;
  }, [logs, pending, autoDraftDone, queue.length, followLatest]);

  useEffect(() => {
    if (!(busy || autoRunning)) return;
    const timer = setInterval(() => {
      loadTaskState();
    }, 1200);
    return () => clearInterval(timer);
  }, [busy, autoRunning, loadTaskState]);

  async function openEditor(chapterId: string) {
    if (busy || autoRunning) {
      toast.info("当前正在生成内容，请先点击「短暂清醒」再进入编辑");
      return;
    }
    const chapter = chapters.find((c) => c.id === chapterId);
    const title = chapter?.title ?? "";
    const fallback = `# ${title || chapterId}\n\n（当前暂无正文，可在此继续编写）\n\n## 本章要点\n${chapter?.premise || "待补充"}\n`;
    const openGen = editorOpenGen.current + 1;
    editorOpenGen.current = openGen;
    setEditingTitle(title);
    setEditContent(fallback);
    setEditingId(chapterId);
    setSelectedChapter(chapterId);
    try {
      const text = await api.readChapterPreview(slug, chapterId);
      if (editorOpenGen.current !== openGen) return;
      setEditContent(text.trim() ? text : fallback);
    } catch (err) {
      if (editorOpenGen.current !== openGen) return;
      toast.error(`章节读取失败，已使用模板打开：${String(err)}`);
    }
  }

  async function saveEditor() {
    if (!editingId) return;
    setSaving(true);
    try {
      await api.updateChapterMeta(slug, editingId, editingTitle);
      await api.writeDraft(slug, editingId, editContent);
      refreshSidebar();
      setEditingId(null);
    } catch (err) {
      toast.error(String(err));
    } finally {
      setSaving(false);
    }
  }

  async function processMessage(
    text: string,
    interrupt: boolean,
    chapterOverride?: string,
    appendUser = true,
  ) {
    if (interrupt) {
      await api.cancelLlmRequest();
      requestGen.current += 1;
      streamGen.current = requestGen.current;
    }
    const gen = requestGen.current;
    streamGen.current = gen;
    const userLine = interrupt ? `[打断创作] ${text}` : text;
    if (appendUser) {
      setLogs((l) => [...l, { role: "你", content: userLine }]);
    }
    setBusy(true);
    setPending("");
    setFailedMessage(null);
    const role = isReview ? "novel-continuity" : "novel-writer";
    const chapterId = chapterOverride || selectedChapter;
    const chapterHint = chapterId ? `当前章节：${chapterId}\n\n` : "";
    try {
      const res = await api.runRoleStep(
        slug,
        role,
        chapterHint + userLine,
        true,
      );
      if (gen !== requestGen.current) {
        return;
      }
      setPending("");
      setFailedMessage(null);
      setLogs((l) => [
        ...l,
        { role: guideName, content: res.content || "（无输出）" },
      ]);
      if (res.phase_suggestion) setPhaseSuggestion(res.phase_suggestion);
      const stamp = new Date().toLocaleString();
      const prev = await api.readTaskLog(slug);
      const assistantSnippet = (res.content || "").replace(/\n/g, " ").slice(0, 500);
      const next = `${prev}\n- [${stamp}] 你：${userLine.replace(/\n/g, " ")}\n- [${stamp}] ${guideName}：${assistantSnippet}\n`;
      await api.writeProjectFile(slug, "workflow/task-log.md", next);
      loadTaskState();
    } catch (err) {
      if (gen === requestGen.current) {
        toast.error(String(err));
        setBusy(false);
        setPending("");
        setFailedMessage({ text, chapterOverride });
      }
    }
  }

  useEffect(() => {
    if (busy || queue.length === 0) return;
    const [head, ...rest] = queue;
    setQueue(rest);
    void processMessage(head, false).then(() => {
      if (rest.length > 0) setQueue(rest);
    });
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [busy, queue.length]);

  async function send(e: FormEvent, interrupt = false) {
    e.preventDefault();
    const text = input.trim();
    if (!text) return;
    setInput("");
    if (!isReview) {
      const handled = await tryHandleLocalCommand(text);
      if (handled) return;
    }
    const targets = extractChapterTargets(text);
    const chapterFromText = targets.length > 0 ? targets[0] : undefined;
    if (chapterFromText) setSelectedChapter(chapterFromText);
    if (busy && !interrupt) {
      setQueue((q) => [...q, text]);
      setLogs((l) => [...l, { role: "系统", content: `已加入队列：${text}` }]);
      return;
    }
    await processMessage(text, interrupt, chapterFromText);
  }

  function extractChapterTargets(text: string): string[] {
    const byId = new Set<string>();
    const idRegex = /ch\s*0*([0-9]{1,3})/gi;
    let m: RegExpExecArray | null = null;
    while ((m = idRegex.exec(text))) {
      const num = Number(m[1]);
      const id = `ch${String(num).padStart(2, "0")}`;
      if (chapters.some((c) => c.id.toLowerCase() === id.toLowerCase())) byId.add(id);
    }
    const cnRegex = /第\s*([0-9]{1,3})\s*章/g;
    while ((m = cnRegex.exec(text))) {
      const idx = Number(m[1]) - 1;
      if (idx >= 0 && idx < chapters.length) byId.add(chapters[idx].id);
    }
    const cnNumRegex = /第\s*([零一二三四五六七八九十百两]{1,4})\s*章/g;
    const cnNumMap: Record<string, number> = {
      零: 0,
      一: 1,
      二: 2,
      两: 2,
      三: 3,
      四: 4,
      五: 5,
      六: 6,
      七: 7,
      八: 8,
      九: 9,
    };
    const cnToNum = (s: string): number => {
      if (s === "十") return 10;
      if (s.includes("十")) {
        const [a, b] = s.split("十");
        const tens = a ? cnNumMap[a] ?? 0 : 1;
        const ones = b ? cnNumMap[b] ?? 0 : 0;
        return tens * 10 + ones;
      }
      let n = 0;
      for (const ch of s) n = n * 10 + (cnNumMap[ch] ?? 0);
      return n;
    };
    while ((m = cnNumRegex.exec(text))) {
      const no = cnToNum(m[1]);
      const idx = no - 1;
      if (idx >= 0 && idx < chapters.length) byId.add(chapters[idx].id);
    }
    return [...byId];
  }

  function parseRenameCommand(text: string): { chapterId: string; title: string } | null {
    const chapterTargets = extractChapterTargets(text);
    const chapterId = chapterTargets[0] ?? selectedChapter;
    if (!chapterId) return null;
    const renameMatch =
      text.match(/(?:标题|章节名).{0,8}(?:改为|改成|叫|设为|换成)\s*[「“"《]?(.*?)[」”"》]?\s*$/) ??
      text.match(/(?:改标题为|标题改为)\s*[「“"《]?(.*?)[」”"》]?\s*$/);
    const title = renameMatch?.[1]?.trim() ?? "";
    if (!title) return null;
    return { chapterId, title };
  }

  async function runAutoDraftTargets(ids: string[]) {
    if (ids.length === 0) return;
    setAutoRunning(true);
    setAutoRetry(null);
    setAutoDraftDone("");
    setPending("");
    setGeneratedChars(0);
    try {
      for (const id of ids) {
        setSelectedChapter(id);
        setGeneratedChars(0);
        const res = await api.autoDraftChapter(slug, id, true);
        const doneText = `${res.chapter_id}章已完成`;
        setAutoDraftDone(doneText);
        setLogs((l) => [
          ...l,
          {
            role: "系统",
            content: `${doneText}（${res.chapter_id} → ${res.filename}）`,
          },
        ]);
        setContinuityTick((t) => t + 1);
        refreshSidebar();
        loadTaskState();
      }
    } catch (err) {
      toast.error(String(err));
      setAutoRetry({ kind: "targets", ids: [...ids] });
    } finally {
      setAutoRunning(false);
    }
  }

  async function tryHandleLocalCommand(text: string): Promise<boolean> {
    const t = text.trim();
    const echo = (msg: string) =>
      setLogs((l) => [...l, { role: "系统", content: `命令回显：${msg}` }]);
    const rename = parseRenameCommand(t);
    if (rename) {
      echo(`修改标题 ${rename.chapterId} -> 《${rename.title}》`);
      await api.updateChapterMeta(slug, rename.chapterId, rename.title);
      refreshSidebar();
      setSelectedChapter(rename.chapterId);
      setLogs((l) => [
        ...l,
        { role: "系统", content: `已将 ${rename.chapterId} 标题改为《${rename.title}》` },
      ]);
      return true;
    }
    if (t.includes("梦游")) {
      echo("触发梦游（连载全部）");
      await runAutoDraftAll();
      return true;
    }
    const writeCmd =
      t.includes("浅眠") ||
      t.includes("起草本章") ||
      t.includes("重写") ||
      t.includes("改写") ||
      (/(写|生成|起草)/.test(t) && /(章|ch)/i.test(t));
    if (writeCmd) {
      const targets = extractChapterTargets(t);
      if (targets.length > 0) {
        echo(`触发浅眠（指定章节）：${targets.join(", ")}`);
        await runAutoDraftTargets(targets);
      } else {
        echo(`触发浅眠（当前章节）：${selectedChapter ?? "未选择"}`);
        await runAutoDraft();
      }
      return true;
    }
    return false;
  }

  async function runAutoDraftAll() {
    setAutoRunning(true);
    setAutoRetry(null);
    setAutoDraftDone("");
    setPending("");
    setGeneratedChars(0);
    try {
      let total = 0;
      while (true) {
        const [chs, dfs] = await Promise.all([
          api.listChapters(slug),
          api.listChapterDrafts(slug),
        ]);
        setChapters(chs);
        setDraftFiles(dfs);
        const draftIds = new Set(dfs.map((f) => f.chapter_id));
        const next = chs.find(
          (c) =>
            !draftIds.has(c.id) &&
            c.status !== "drafted" &&
            c.status !== "reviewed" &&
            c.status !== "final",
        );
        if (!next) break;
        setSelectedChapter(next.id);
        setGeneratedChars(0);
        const res = await api.autoDraftChapter(slug, next.id, true);
        total += 1;
        const doneText = `${res.chapter_id}章已完成`;
        setAutoDraftDone(doneText);
        setLogs((l) => [
          ...l,
          {
            role: "系统",
            content: `${doneText}（${res.chapter_id} → ${res.filename}）`,
          },
        ]);
        refreshSidebar();
        loadTaskState();
      }
      setLogs((l) => [
        ...l,
        {
          role: "系统",
          content: `自动连载完成，共 ${total} 章`,
        },
      ]);
    } catch (err) {
      toast.error(String(err));
      setAutoRetry({ kind: "all" });
    } finally {
      setAutoRunning(false);
    }
  }

  async function runAutoDraft() {
    if (!selectedChapter) {
      toast.info("请先在左侧选择章节");
      return;
    }
    setAutoRunning(true);
    setAutoRetry(null);
    setAutoDraftDone("");
    setPending("");
    setGeneratedChars(0);
    try {
      const res = await api.autoDraftChapter(slug, selectedChapter, true);
      const doneText = `${res.chapter_id}章已完成`;
      setAutoDraftDone(doneText);
      setLogs((l) => [
        ...l,
        {
          role: "系统",
          content: `${doneText}（${res.chapter_id} → ${res.filename}）`,
        },
      ]);
      setContinuityTick((t) => t + 1);
      refreshSidebar();
      loadTaskState();
      await api.readTaskLog(slug).then((text) => {
        if (!text.trim()) return;
        const lines = text
          .split("\n")
          .filter((l) => l.startsWith("- "))
          .map((l) => ({ role: "任务", content: l.slice(2) }));
        setLogs(lines);
      });
    } catch (err) {
      toast.error(String(err));
      setAutoRetry({ kind: "single" });
    } finally {
      setAutoRunning(false);
    }
  }

  async function retryFailedMessage() {
    if (!failedMessage || busy) return;
    await processMessage(
      failedMessage.text,
      false,
      failedMessage.chapterOverride,
      false,
    );
  }

  async function retryAuto() {
    if (!autoRetry || autoRunning) return;
    if (autoRetry.kind === "single") {
      await runAutoDraft();
      return;
    }
    if (autoRetry.kind === "all") {
      await runAutoDraftAll();
      return;
    }
    await runAutoDraftTargets(autoRetry.ids);
  }

  if (editingId) {
    const ch = chapters.find((c) => c.id === editingId);
    return (
      <div className="drafting-editor card tavern-panel">
        <div className="editor-toolbar">
          <button type="button" className="secondary" onClick={() => setEditingId(null)}>
            ← 返回聊天
          </button>
          <span>
            编辑 {editingId} {ch?.title ? `· ${ch.title}` : ""}
          </span>
          <input
            value={editingTitle}
            onChange={(e) => setEditingTitle(e.target.value)}
            placeholder="章节标题"
            className="editor-title-input"
          />
          <button type="button" onClick={saveEditor} disabled={saving}>
            {saving ? "保存中…" : "保存草稿"}
          </button>
          {(busy || autoRunning) && (
            <button
              type="button"
              className="secondary warn"
              onClick={() => void api.cancelLlmRequest()}
              title="中断当前 AI 生成任务"
            >
              短暂清醒
            </button>
          )}
        </div>
        <textarea
          className="draft-editor"
          value={editContent}
          onChange={(e) => setEditContent(e.target.value)}
        />
      </div>
    );
  }

  const volumeGroups = groupByVolume(chapters);
  const draftChapterIds = useMemo(
    () => new Set(draftFiles.map((f) => f.chapter_id)),
    [draftFiles],
  );

  function chapterHasContent(ch: ChapterEntry) {
    return (
      draftChapterIds.has(ch.id) ||
      ch.status === "drafting" ||
      ch.status === "drafted" ||
      ch.status === "reviewed" ||
      ch.status === "final"
    );
  }
  const liveCount = logs.length;
  const fixedCount = freezeAtLogCount ?? liveCount;
  const renderEnd = followLatest ? liveCount : fixedCount;
  const renderStart = Math.max(0, renderEnd - historyPages * PAGE_SIZE);
  const renderedLogs = logs.slice(renderStart, renderEnd);

  function handleLogScroll() {
    const el = logScrollRef.current;
    if (!el) return;
    const nearBottom = el.scrollTop + el.clientHeight >= el.scrollHeight - 24;
    if (nearBottom) {
      if (!followLatest) {
        setFollowLatest(true);
        setFreezeAtLogCount(null);
        setHistoryPages(1);
      }
    } else if (followLatest) {
      setFollowLatest(false);
      setFreezeAtLogCount(logs.length);
      setHistoryPages(1);
    }
    if (el.scrollTop <= 8) {
      const maxPages = Math.max(1, Math.ceil((followLatest ? liveCount : fixedCount) / PAGE_SIZE));
      setHistoryPages((p) => Math.min(maxPages, p + 1));
    }
  }

  return (
    <div className="drafting-layout">
      <aside className="card tavern-panel drafting-files">
        <h3>{isReview ? "章节 · 审校" : "章节稿本"}</h3>
        {chapters.length === 0 ? (
          <p className="muted">尚无章节，请先完成章节划分。</p>
        ) : (
          volumeGroups.map(([vol, items]) => (
            <div key={vol} className="volume-group">
              <h4 className="volume-label">{vol}</h4>
              <ul className="chapter-list">
                {items.map((ch) => (
                  <li key={ch.id}>
                    <button
                      type="button"
                      className={
                        selectedChapter === ch.id ? "chapter active" : "chapter"
                      }
                      onClick={() => {
                        setSelectedChapter(ch.id);
                      }}
                      onDoubleClick={() => {
                        setSelectedChapter(ch.id);
                        void openEditor(ch.id);
                      }}
                      title="单击选择章节，双击进入编辑"
                    >
                      <span className="ch-id">{ch.id}</span>
                      <span className="ch-title">{ch.title || "未命名"}</span>
                      <span className="ch-meta">
                        <span className="ch-status">{ch.status}</span>
                        {!chapterHasContent(ch) && (
                          <span className="ch-todo-badge">TODO</span>
                        )}
                      </span>
                    </button>
                  </li>
                ))}
              </ul>
            </div>
          ))
        )}
        {draftFiles.length > 0 && (
          <>
            <h4 className="draft-files-heading">稿本文件</h4>
            <ul className="draft-file-list">
              {draftFiles.map((f) => (
                <li key={`${f.chapter_id}-${f.filename}`}>
                  <button
                    type="button"
                    className="draft-file-btn"
                    onClick={() => openEditor(f.chapter_id)}
                  >
                    {f.chapter_id}/{f.filename}
                  </button>
                </li>
              ))}
            </ul>
          </>
        )}
        {selectedChapter && isReview && (
          <ContinuityBadge
            slug={slug}
            chapterId={selectedChapter}
            refreshKey={continuityTick}
          />
        )}
      </aside>
      <section className="card tavern-panel drafting-chat">
        <h3>{isReview ? "审校任务日志" : "创作任务日志"}</h3>
        {taskState && taskState.total_chapters > 0 && (
          <div className="task-progress">
            <div className="task-progress-bar">
              <div
                className="task-progress-fill"
                style={{
                  width: `${Math.min(100, (taskState.drafted_count / taskState.total_chapters) * 100)}%`,
                }}
              />
            </div>
            <p className="muted task-progress-label">
              已起草 {taskState.drafted_count}/{taskState.total_chapters} 章
              {taskState.pending_count > 0 && ` · 待写 ${taskState.pending_count}`}
              {taskState.current_chapter_id &&
                ` · 当前 ${taskState.current_chapter_id}`}
              {taskState.status === "writing" && " · 写作中"}
              {taskState.status === "auto_run" && " · 自动连载"}
            </p>
          </div>
        )}
        {phaseSuggestion && (
          <p className="phase-suggestion">{phaseSuggestion}</p>
        )}
        <p className="muted">
          {isReview
            ? "章节写作结束后会自动生成摘要并执行一致性审校；对话记录会写入任务日志。"
            : "可随时留言；忙碌时排队；「打断」会忽略进行中的回复。"}
        </p>
        {!isReview && (
          <div className="drafting-toolbar">
            <button
              type="button"
              className="secondary"
              disabled={autoRunning || busy || chapters.length === 0}
              onClick={runAutoDraft}
              title="对当前选中章节进行一次重写/起草"
            >
              {autoRunning ? "浅眠中…" : "浅眠"}
            </button>
            <button
              type="button"
              className="secondary"
              disabled={autoRunning || busy || chapters.length === 0}
              onClick={runAutoDraftAll}
              title="按章节顺序自动连载全部待写章节"
            >
              梦游
            </button>
            {(busy || autoRunning) && (
              <button
                type="button"
                className="secondary warn"
                onClick={() => void api.cancelLlmRequest()}
                title="中断当前 AI 生成任务"
              >
                短暂清醒
              </button>
            )}
          </div>
        )}
        <div className="chat-messages task-log" ref={logScrollRef} onScroll={handleLogScroll}>
          {renderStart > 0 && <p className="muted">向上滚动加载更早记录…</p>}
          {renderedLogs.map((line, i) => (
            <div
              key={`${renderStart + i}-${line.role}`}
              className={`msg msg-${line.role === "你" ? "user" : line.role === "系统" ? "system" : "guide"}`}
            >
              <strong>{line.role}</strong>
              <pre>{line.content}</pre>
            </div>
          ))}
          {pending && !autoRunning && followLatest && (
            <div className="msg msg-guide">
              <strong>{guideName}</strong>
              <pre>{pending}</pre>
            </div>
          )}
          {!pending && autoDraftDone && !autoRunning && followLatest && (
            <div className="msg msg-system">
              <strong>系统</strong>
              <pre>{autoDraftDone}</pre>
            </div>
          )}
          {(busy || autoRunning) && !pending && followLatest && (
            <ThinkingIndicator
              text={
                autoRunning
                  ? `${guideName}正在自动起草 ${taskState?.current_chapter_id ?? selectedChapter ?? ""}（已生成约 ${generatedChars} 字）`
                  : `${guideName}正在处理你的请求`
              }
            />
          )}
          {failedMessage && !busy && !pending && followLatest && (
            <GuideBrainOverloadRetry
              guideName={guideName}
              onRetry={() => void retryFailedMessage()}
            />
          )}
          {autoRetry && !autoRunning && !pending && followLatest && (
            <GuideBrainOverloadRetry
              guideName={guideName}
              onRetry={() => void retryAuto()}
            />
          )}
          {queue.length > 0 && (
            <p className="muted">队列中还有 {queue.length} 条消息</p>
          )}
        </div>
        {!followLatest && (
          <div className="drafting-toolbar">
            <button
              type="button"
              className="secondary"
              onClick={() => {
                setFollowLatest(true);
                setFreezeAtLogCount(null);
                setHistoryPages(1);
                const el = logScrollRef.current;
                if (el) el.scrollTop = el.scrollHeight;
              }}
            >
              回到底部
            </button>
          </div>
        )}
        <form className="chat-input" onSubmit={(e) => send(e, false)}>
          <textarea
            rows={3}
            value={input}
            onChange={(e) => setInput(e.target.value)}
            placeholder={
              isReview
                ? "说明审校关注点，或要求检查某处设定…"
                : "补充指令、修改方向，或讨论当前章节…"
            }
          />
          <div className="drafting-input-actions">
            <button
              type="submit"
              disabled={!input.trim() || autoRunning}
              title="发送这条创作指令给当前角色"
            >
              {busy ? "排队喝一杯" : "喝一杯"}
            </button>
            {!isReview && (
              <button
                type="button"
                className="secondary warn"
                disabled={!input.trim() || !busy}
                onClick={(e) => send(e as unknown as FormEvent, true)}
                title="立即打断当前任务并发送这条新指令"
              >
                打断并发送
              </button>
            )}
          </div>
        </form>
      </section>
    </div>
  );
}
