import { useCallback, useEffect, useState } from "react";
import { api } from "../lib/api";
import { useToast } from "../context/ToastContext";
import { useChatStream } from "../hooks/useChatStream";
import { useLazyMessageWindow } from "../hooks/useLazyMessageWindow";
import type { RoleInfo } from "../lib/types";
import GuideBrainOverloadRetry from "./GuideBrainOverloadRetry";
import ThinkingIndicator from "./ThinkingIndicator";

interface Message {
  role: "user" | "assistant";
  content: string;
}

interface Props {
  slug: string;
  roles: RoleInfo[];
  chapterId?: string;
  defaultRole?: string;
  suggestedRoles?: string[];
  phaseHint?: string;
  onContinuitySaved?: () => void;
}

export default function ChatPanel({
  slug,
  roles,
  chapterId,
  defaultRole = "novel-writer",
  suggestedRoles = [],
  phaseHint,
  onContinuitySaved,
}: Props) {
  const toast = useToast();
  const [roleSkill, setRoleSkill] = useState(defaultRole);
  const [input, setInput] = useState("");
  const [messages, setMessages] = useState<Message[]>([]);
  const [pending, setPending] = useState("");
  const [busy, setBusy] = useState(false);
  const [model, setModel] = useState("");
  const [failedRequest, setFailedRequest] = useState<{
    userMessage: string;
    roleAtRequest: string;
  } | null>(null);
  const {
    scrollRef,
    followLatest,
    renderStart,
    renderedItems: renderedMessages,
    onScroll: onMessagesScroll,
    scrollToBottom,
  } = useLazyMessageWindow(messages, [pending, busy, roleSkill], 80);

  useEffect(() => {
    if (defaultRole) setRoleSkill(defaultRole);
  }, [defaultRole]);

  const appendPending = useCallback((chunk: string) => {
    setPending((p) => p + chunk);
  }, []);

  const finishStream = useCallback(() => {
    setBusy(false);
  }, []);

  useChatStream(appendPending, finishStream);

  const roleLabel = (id: string) =>
    roles.find((r) => r.id === id)?.label ?? id;

  async function send() {
    const text = input.trim();
    if (!text || busy) return;
    setInput("");
    setFailedRequest(null);
    setMessages((m) => [...m, { role: "user", content: text }]);
    setBusy(true);
    setPending("");

    const userMessage = chapterId
      ? `当前章节：${chapterId}\n\n${text}`
      : text;

    try {
      const res = await api.runRoleStep(slug, roleSkill, userMessage, true);
      setModel(res.model);
      setPending("");
      setFailedRequest(null);
      if (res.content.trim()) {
        setMessages((m) => [
          ...m,
          { role: "assistant", content: res.content },
        ]);
      }
      setBusy(false);
    } catch (err) {
      toast.error(String(err));
      setPending("");
      setBusy(false);
      setFailedRequest({
        userMessage,
        roleAtRequest: roleSkill,
      });
    }
  }

  async function retrySend() {
    if (!failedRequest || busy) return;
    setBusy(true);
    setPending("");
    try {
      const res = await api.runRoleStep(
        slug,
        failedRequest.roleAtRequest,
        failedRequest.userMessage,
        true,
      );
      setModel(res.model);
      setPending("");
      setFailedRequest(null);
      if (res.content.trim()) {
        setMessages((m) => [
          ...m,
          { role: "assistant", content: res.content },
        ]);
      }
      setBusy(false);
    } catch (err) {
      toast.error(String(err));
      setPending("");
      setBusy(false);
    }
  }

  async function saveDraft() {
    const last = [...messages].reverse().find((m) => m.role === "assistant");
    if (!last || !chapterId) {
      toast.info("请选择章节，且需有一条助手回复");
      return;
    }
    try {
      await api.writeDraft(slug, chapterId, last.content);
      toast.success(`已写入 drafts/${chapterId}/`);
    } catch (err) {
      toast.error(String(err));
    }
  }

  async function saveContinuity() {
    const last = [...messages].reverse().find((m) => m.role === "assistant");
    if (!last || !chapterId) {
      toast.info("请选择章节，且需有一条审校回复");
      return;
    }
    try {
      const review = await api.saveContinuityReview(
        slug,
        chapterId,
        last.content,
      );
      toast.info(
        review.passed
          ? `审校通过，已写入 reviews/${chapterId}-continuity.json`
          : `发现 ${review.issues.length} 项问题，已写入审校报告`,
      );
      onContinuitySaved?.();
    } catch (err) {
      toast.error(String(err));
    }
  }

  return (
    <div className="chat-panel card tavern-panel">
      {phaseHint && <p className="muted chat-phase-hint">{phaseHint}</p>}
      <div className="chat-toolbar">
        <select
          value={roleSkill}
          onChange={(e) => setRoleSkill(e.target.value)}
          disabled={busy}
        >
          {roles.map((r) => (
            <option key={r.id} value={r.id}>
              {r.label}
              {suggestedRoles.includes(r.id) ? " ★" : ""}
            </option>
          ))}
        </select>
        {model && <span className="muted">模型：{model}</span>}
        {chapterId && roleSkill === "novel-continuity" && (
          <button type="button" className="secondary" onClick={saveContinuity}>
            保存审校 JSON
          </button>
        )}
        {chapterId && roleSkill !== "novel-continuity" && (
          <button type="button" className="secondary" onClick={saveDraft}>
            确认写入草稿
          </button>
        )}
      </div>
      {suggestedRoles.length > 0 && (
        <div className="role-quick-picks">
          {suggestedRoles.map((id) => (
            <button
              key={id}
              type="button"
              className={roleSkill === id ? "" : "secondary"}
              onClick={() => setRoleSkill(id)}
              disabled={busy}
            >
              {roleLabel(id)}
            </button>
          ))}
        </div>
      )}
      <div className="chat-messages" ref={scrollRef} onScroll={onMessagesScroll}>
        {renderStart > 0 && <p className="muted">向上滚动加载更早记录…</p>}
        {messages.length === 0 && !pending && (
          <p className="muted">
            与{roleLabel(roleSkill)}对话，产出会写入本地 novels/{slug}/
          </p>
        )}
        {renderedMessages.map((m, i) => (
          <div key={`${renderStart + i}-${m.role}`} className={`msg msg-${m.role}`}>
            <strong>{m.role === "user" ? "你" : roleLabel(roleSkill)}</strong>
            <pre>{m.content}</pre>
          </div>
        ))}
        {pending && followLatest && (
          <div className="msg msg-assistant">
            <strong>{roleLabel(roleSkill)}</strong>
            <pre>{pending}</pre>
          </div>
        )}
        {busy && !pending && followLatest && (
          <ThinkingIndicator text={`${roleLabel(roleSkill)}在思考回复`} />
        )}
        {failedRequest && !busy && !pending && followLatest && (
          <GuideBrainOverloadRetry
            guideName={roleLabel(failedRequest.roleAtRequest)}
            onRetry={() => void retrySend()}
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
      <div className="chat-input">
        <textarea
          rows={3}
          value={input}
          onChange={(e) => setInput(e.target.value)}
          placeholder={
            chapterId
              ? "描述本章要写什么，或给出修改意见…"
              : "说明本阶段目标，例如：生成世界观大纲、列出 30 章章表…"
          }
          disabled={busy}
        />
        <button type="button" onClick={send} disabled={busy}>
          {busy ? "生成中…" : "发送"}
        </button>
      </div>
    </div>
  );
}
