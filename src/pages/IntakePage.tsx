import { FormEvent, useCallback, useEffect, useMemo, useRef, useState } from "react";
import { Link, useNavigate, useParams, useSearchParams } from "react-router-dom";
import GuideBrainOverloadRetry from "../components/GuideBrainOverloadRetry";
import GuidePortrait from "../components/GuidePortrait";
import ThinkingIndicator from "../components/ThinkingIndicator";
import TavernActionButton from "../components/TavernActionButton";
import { useToast } from "../context/ToastContext";
import { useChatStream } from "../hooks/useChatStream";
import { useLazyMessageWindow } from "../hooks/useLazyMessageWindow";
import { api } from "../lib/api";
import type { GuideInfo, IntakeTurn } from "../lib/types";

type QuestionRetryMode = "next" | "swap" | "finish";

export default function IntakePage() {
  const { guideId } = useParams<{ guideId: string }>();
  const navigate = useNavigate();
  const [searchParams] = useSearchParams();

  const [guide, setGuide] = useState<GuideInfo | null>(null);
  const [slug, setSlug] = useState("");
  const [bookTitle, setBookTitle] = useState("");
  const [phase, setPhase] = useState<"intro" | "chat" | "ending" | "committing">("intro");
  const [opening, setOpening] = useState("");
  const [firstQuestion, setFirstQuestion] = useState("");
  const [history, setHistory] = useState<IntakeTurn[]>([]);
  const [input, setInput] = useState("");
  const [questionRetry, setQuestionRetry] = useState<QuestionRetryMode | null>(
    null,
  );
  const [busy, setBusy] = useState(false);
  const [pending, setPending] = useState("");
  const [ready, setReady] = useState(false);
  const [saveHint, setSaveHint] = useState("");
  const [readyForFinish, setReadyForFinish] = useState(false);
  const [readinessHint, setReadinessHint] = useState("先和引路人多聊一点设定。");
  const [checkingReadiness, setCheckingReadiness] = useState(false);
  const saveTimer = useRef<ReturnType<typeof setTimeout> | null>(null);
  const finishRetryTurns = useRef<IntakeTurn[] | null>(null);
  const toast = useToast();

  const guideName = guide?.name ?? "引导";
  const userAnswerCount = useMemo(
    () => history.filter((t) => t.role === "你").length,
    [history],
  );
  const canCheers = readyForFinish && input.trim().length > 0;
  const canSwapMenu =
    phase === "chat" &&
    history.length > 0 &&
    history[history.length - 1]?.role !== "你";
  const {
    scrollRef,
    followLatest,
    renderStart,
    renderedItems: renderedHistory,
    onScroll: onHistoryScroll,
    scrollToBottom,
  } = useLazyMessageWindow(
    history,
    [pending, busy, phase, questionRetry],
    80,
  );

  const finishStream = useCallback(() => {
    setBusy(false);
    setPending("");
  }, []);

  const appendPending = useCallback((chunk: string) => {
    setPending((p) => p + chunk);
  }, []);

  useChatStream(appendPending, finishStream);

  const persistProgress = useCallback(
    (h: IntakeTurn[], p: string, draft = "") => {
      if (!guideId || !slug) return;
      if (saveTimer.current) clearTimeout(saveTimer.current);
      saveTimer.current = setTimeout(() => {
        void api
          .saveIntakeProgress(guideId, slug, h, p, draft)
          .then(() => setSaveHint("已自动保存"))
          .catch(() => setSaveHint(""));
      }, 400);
    },
    [guideId, slug],
  );

  useEffect(() => {
    if (!guideId) {
      navigate("/create", { replace: true });
      return;
    }
    setReady(false);
    Promise.all([
      api.listGuides(),
      api.getIntakeScript(guideId),
      api.ensureIntakeNovel(guideId, searchParams.get("slug") ?? undefined),
    ])
      .then(([guides, script, ensured]) => {
        const g = guides.find((x) => x.id === guideId);
        if (!g) throw new Error(`未找到引导者：${guideId}`);
        setGuide(g);
        setOpening(script.opening || g.opening);
        setFirstQuestion(script.first_question);
        setSlug(ensured.slug);
        setBookTitle(ensured.title);
        const expectedPath = `/create/${guideId}?slug=${encodeURIComponent(ensured.slug)}`;
        if (window.location.pathname + window.location.search !== expectedPath) {
          navigate(expectedPath, { replace: true });
        }
        if (ensured.history.length > 0) {
          setHistory(ensured.history);
          const hasUser = ensured.history.some((t) => t.role === "你");
          setPhase(
            hasUser || ensured.phase === "chat" ? "chat" : "intro",
          );
        } else {
          setPhase("intro");
        }
        setInput(ensured.draft_input ?? "");
        if (ensured.created) {
          setSaveHint("已登记新书，对话将自动保存");
        }
      })
      .catch((e) => {
        toast.error(String(e));
      })
      .finally(() => setReady(true));
  }, [guideId, navigate, searchParams, toast]);

  useEffect(() => {
    if (!ready || !slug || phase === "intro" || history.length === 0) return;
    persistProgress(history, phase, input);
  }, [ready, slug, history, phase, input, persistProgress]);

  useEffect(() => {
    if (phase !== "chat" || !guideId) return;
    const hasUserAnswer = history.some((t) => t.role === "你");
    if (!hasUserAnswer) {
      setReadyForFinish(false);
      setReadinessHint("先和引路人多聊一点设定。");
      return;
    }
    let cancelled = false;
    const timer = setTimeout(() => {
      setCheckingReadiness(true);
      api
        .intakeCheckReadiness(guideId, history)
        .then((res) => {
          if (cancelled) return;
          setReadyForFinish(res.ready);
          setReadinessHint(
            res.reason || (res.ready ? "可以进入下一阶段。" : "建议继续补充设定。"),
          );
        })
        .catch(() => {
          if (cancelled) return;
          setReadyForFinish(false);
          setReadinessHint("AI 判断暂时失败，继续聊几句后会重试。");
        })
        .finally(() => {
          if (!cancelled) setCheckingReadiness(false);
        });
    }, 450);
    return () => {
      cancelled = true;
      clearTimeout(timer);
    };
  }, [phase, guideId, history]);

  function startChat() {
    if (!guide || !firstQuestion) return;
    const turns: IntakeTurn[] = [
      { role: guide.name, content: opening },
      { role: guide.name, content: firstQuestion },
    ];
    setHistory(turns);
    setPhase("chat");
    persistProgress(turns, "chat");
  }

  async function askNextQuestion(turns: IntakeTurn[]) {
    if (!guideId) return;
    const count = turns.filter((t) => t.role === "你").length;
    setBusy(true);
    setPending("");
    setQuestionRetry(null);
    try {
      const q = await api.intakeNextQuestion(guideId, turns, count, true);
      setPending("");
      const next = [...turns, { role: guideName, content: q }];
      setHistory(next);
      persistProgress(next, "chat", input);
    } catch (err) {
      toast.error("下一问生成失败，可点“继续思考”重试");
      setQuestionRetry("next");
      setPending("");
      setBusy(false);
    }
  }

  async function swapMenu() {
    if (!guideId || busy || !canSwapMenu) return;
    const count = userAnswerCount;
    const base = history.slice(0, -1);
    setBusy(true);
    setPending("");
    setQuestionRetry(null);
    try {
      const q = await api.intakeSwapQuestion(guideId, history, count, true);
      setPending("");
      const next = [...base, { role: guideName, content: q }];
      setHistory(next);
      persistProgress(next, "chat", input);
    } catch (err) {
      toast.error("换问题失败，可点“继续思考”重试");
      setQuestionRetry("swap");
      setPending("");
      setBusy(false);
    }
  }

  function retryQuestionGen() {
    if (busy || !questionRetry) return;
    if (questionRetry === "swap") {
      void swapMenu();
    } else if (questionRetry === "finish") {
      if (finishRetryTurns.current) {
        void endConversationWithHistory(finishRetryTurns.current);
      }
    } else {
      void askNextQuestion(history);
    }
  }

  async function submitAnswer(e: FormEvent) {
    e.preventDefault();
    const answer = input.trim();
    if (!answer || busy || phase !== "chat") return;
    setInput("");
    const turns: IntakeTurn[] = [...history, { role: "你", content: answer }];
    setHistory(turns);
    await askNextQuestion(turns);
  }

  async function pauseAndLeave() {
    if (saveTimer.current) {
      clearTimeout(saveTimer.current);
      saveTimer.current = null;
    }
    if (guideId && slug) {
      try {
        await api.saveIntakeProgress(guideId, slug, history, phase, input);
      } catch {
        /* 仍允许离开，避免卡住 */
      }
    }
    navigate("/");
  }

  async function endConversationWithHistory(turns: IntakeTurn[]) {
    if (!guideId || !slug) return;
    setQuestionRetry(null);
    finishRetryTurns.current = turns;
    setPending("");
    setPhase("ending");
    setBusy(true);
    try {
      const settings = await api.finalizeIntakeSettings(guideId, turns);
      setPhase("committing");
      await api.finalizeSettingsChat(guideId, slug, settings, turns);
      navigate(`/novel/${slug}`);
    } catch (err) {
      toast.error(String(err));
      setQuestionRetry("finish");
      setPhase("chat");
    } finally {
      setBusy(false);
    }
  }

  async function cheersAndFinish() {
    if (!guideId || !slug || busy || !canCheers) return;
    setQuestionRetry(null);
    setPending("");
    setBusy(true);
    let turns = history;
    const answer = input.trim();
    if (answer) {
      turns = [...history, { role: "你", content: answer }];
      setInput("");
      setHistory(turns);
    }
    setPhase("ending");
    await endConversationWithHistory(turns);
  }

  if (!guideId) return null;

  if (!ready) {
    return <p className="muted">正在准备你的书架位置…</p>;
  }

  return (
    <div className="tavern-page intake-page">
      <div className="intake-layout">
        {guide && (
          <aside
            className="intake-aside card tavern-panel"
            style={{ ["--guide-accent" as string]: guide.accent }}
          >
            <GuidePortrait guide={guide} className="intake-portrait" />
            <h3>{guide.name}</h3>
            <p className="guide-title">
              {guide.species} · {guide.title}
            </p>
            <span className="guide-style-tag">{guide.style_label}</span>
            <p className="muted aside-hint">{guide.style_hint}</p>
            <p className="intake-book-label">
              当前书目
              <br />
              <strong>{bookTitle}</strong>
            </p>
            {saveHint && <p className="muted save-hint">{saveHint}</p>}
            {phase === "chat" && (
              <p className="intake-progress">
                AI判断：
                <strong>{canCheers ? " 已可进入下一阶段" : " 继续完善中"}</strong>
                {checkingReadiness ? "（判断中…）" : `（${readinessHint}）`}
                <span className="intake-swap-hint">
                  「换张菜单」不会污染当前故事线
                </span>
              </p>
            )}
          </aside>
        )}

        <div className="intake-main">
          <div className="card tavern-panel intake-header">
            <Link to="/create" className="back-link">
              ← 换一桌点单
            </Link>
            <h2>第一阶段 · 把故事说清楚</h2>
            <p className="muted">
              坐下点单后会登记为《{bookTitle}》，对话自动写入本书；可随时回吧台，下次点「继续点单」接着聊。
            </p>
          </div>

          <div className="card tavern-panel intake-chat">
            <div className="chat-messages" ref={scrollRef} onScroll={onHistoryScroll}>
              {renderStart > 0 && <p className="muted">向上滚动加载更早记录…</p>}
              {renderedHistory.map((t, i) => (
                <div
                  key={`${renderStart + i}-${t.role}`}
                  className={`msg msg-${t.role === "你" ? "user" : "guide"}`}
                >
                  <strong>{t.role}</strong>
                  <pre>{t.content}</pre>
                </div>
              ))}
              {pending && followLatest && (
                <div className="msg msg-guide">
                  <strong>{guideName}</strong>
                  <pre>{pending}</pre>
                </div>
              )}
              {questionRetry && !busy && !pending && phase === "chat" && followLatest && (
                <GuideBrainOverloadRetry
                  guideName={guideName}
                  onRetry={() => retryQuestionGen()}
                />
              )}
              {busy && !pending && phase === "chat" && followLatest && (
                <ThinkingIndicator text={`${guideName}在想下一个问题`} />
              )}
              {(phase === "ending" || phase === "committing") && followLatest && (
                <ThinkingIndicator
                  text={
                    phase === "committing"
                      ? "正在保存设定并进入下一阶段…"
                      : `${guideName}正在整理设定…`
                  }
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

            {phase === "intro" && firstQuestion && guide && (
              <div className="intake-intro">
                <p className="opening-line">{opening}</p>
                <TavernActionButton
                  type="button"
                  variant="plain"
                  onClick={startChat}
                  disabled={busy}
                >
                  {history.length > 0 ? "继续点单" : "坐下点单"}
                </TavernActionButton>
              </div>
            )}

            {phase === "chat" && (
              <>
                <form className="chat-input" onSubmit={submitAnswer}>
                  <textarea
                    rows={4}
                    value={input}
                    onChange={(e) => setInput(e.target.value)}
                    placeholder="随便说，长短都可以…"
                    disabled={busy}
                  />
                  <div className="intake-actions">
                    <button type="submit" disabled={busy || !input.trim()}>
                      小酌一杯
                    </button>
                    <TavernActionButton
                      type="button"
                      variant="cheers"
                      className="intake-cheers-btn"
                      disabled={!canCheers || busy}
                      title={
                        canCheers
                          ? "先提交当前回答，再结束设定聊天"
                          : readyForFinish
                            ? "请先在输入框补充一句，再猛喝一口"
                            : readinessHint
                      }
                      onClick={() => void cheersAndFinish()}
                    >
                      猛喝一口
                    </TavernActionButton>
                    <button
                      type="button"
                      className="secondary intake-swap-btn"
                      onClick={() => void swapMenu()}
                      disabled={busy || !canSwapMenu}
                      title={
                        canSwapMenu
                          ? "不想答这题？换一道别的问题，不算你已回答的一轮"
                          : "等引路人问完题后可换"
                      }
                    >
                      换张菜单
                    </button>
                    <button
                      type="button"
                      className="secondary"
                      onClick={() => void pauseAndLeave()}
                      disabled={busy}
                    >
                      稍后继续
                    </button>
                  </div>
                </form>
              </>
            )}
          </div>
        </div>
      </div>
    </div>
  );
}
