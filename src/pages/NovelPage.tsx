import { useCallback, useEffect, useState } from "react";
import { Link, useNavigate, useParams } from "react-router-dom";
import GuidePortrait from "../components/GuidePortrait";
import PhasePipeline from "../components/PhasePipeline";
import WorkflowChatStage from "../components/WorkflowChatStage";
import DraftingWorkspace from "../components/DraftingWorkspace";
import { useToast } from "../context/ToastContext";
import { api } from "../lib/api";
import type { NovelWorkspace } from "../lib/types";

function normalizePhase(phase: string): string {
  return phase;
}

export default function NovelPage() {
  const { slug = "" } = useParams();
  const navigate = useNavigate();
  const [workspace, setWorkspace] = useState<NovelWorkspace | null>(null);
  const [openingFolder, setOpeningFolder] = useState(false);
  const [hasContent, setHasContent] = useState(false);
  const toast = useToast();

  const load = useCallback(() => {
    if (!slug) return;
    api
      .getNovelWorkspace(slug)
      .then(setWorkspace)
      .catch((e) => {
        toast.error(String(e));
      });
  }, [slug, toast]);

  useEffect(() => {
    load();
  }, [load]);

  useEffect(() => {
    if (!slug) return;
    api
      .listChapterDrafts(slug)
      .then((d) => setHasContent(d.length > 0))
      .catch(() => setHasContent(false));
  }, [slug, workspace?.meta.phase]);

  async function openFolder() {
    if (!slug) return;
    setOpeningFolder(true);
    try {
      await api.openNovelFolder(slug);
    } catch (e) {
      toast.error(String(e));
    } finally {
      setOpeningFolder(false);
    }
  }

  if (!slug) return null;

  const meta = workspace?.meta;
  const guide = workspace?.guide ?? null;
  const plan = workspace?.phase_plan;
  const phase = normalizePhase(meta?.phase ?? "title_pitch");
  const canExport =
    hasContent &&
    (phase === "drafting" || phase === "review" || phase === "done");

  useEffect(() => {
    if (
      workspace?.meta.phase === "settings_chat" &&
      workspace.meta.guide_id
    ) {
      navigate(
        `/create/${workspace.meta.guide_id}?slug=${encodeURIComponent(workspace.meta.slug)}`,
        { replace: true },
      );
    }
  }, [workspace, navigate]);

  return (
    <div className="tavern-page novel-workspace">
      <div className="novel-top card tavern-panel">
        <Link to="/" className="back-link">
          ← 回吧台
        </Link>
        <div className="novel-top-row">
          {guide && (
            <aside
              className="novel-guide-mini"
              style={{ ["--guide-accent" as string]: guide.accent }}
            >
              <GuidePortrait guide={guide} className="novel-guide-thumb" />
              <div>
                <span className="guide-style-tag">{guide.style_label}</span>
                <p className="novel-guide-name">引路人 · {guide.name}</p>
              </div>
            </aside>
          )}
          <div className="novel-top-main">
            <h2>{meta?.title ?? slug}</h2>
            <p className="muted">
              {meta?.genre && <span>{meta.genre} · </span>}
              人称 {meta?.pov ?? "—"} · 语气 {meta?.tone ?? "—"}
            </p>
            {workspace?.pitch_excerpt && (
              <p className="pitch-excerpt">{workspace.pitch_excerpt}…</p>
            )}
            <div className="novel-actions">
              <button
                type="button"
                className="secondary"
                onClick={() => void openFolder()}
                disabled={openingFolder}
              >
                {openingFolder ? "正在连接源头…" : "梦境源头"}
              </button>
              <button
                type="button"
                className="secondary"
                disabled={!canExport}
                title={
                  canExport
                    ? "导出小说"
                    : "需在正文阶段且至少有一章有内容才能导出小说"
                }
                onClick={async () => {
                  if (!canExport) {
                    toast.info("需在正文阶段且至少有一章有内容才能导出小说");
                    return;
                  }
                  try {
                    const text = await api.exportNovel(slug);
                    toast.success(`已导出 exports/full.md（${text.length} 字）`);
                  } catch (e) {
                    toast.error(String(e));
                  }
                }}
              >
                梦境析出
              </button>
              {phase === "drafting" && (
                <button
                  type="button"
                  className="secondary warn"
                  onClick={async () => {
                    if (
                      !window.confirm(
                        "确定回到大纲阶段重写吗？当前写作内容会保留为各章 v1 版本。",
                      )
                    ) {
                      return;
                    }
                    try {
                      await api.rollbackToOutline(slug);
                      toast.info("已回到大纲阶段，可继续重写大纲");
                      load();
                    } catch (e) {
                      toast.error(String(e));
                    }
                  }}
                >
                  梦境重构
                </button>
              )}
            </div>
          </div>
        </div>
        {plan && <PhasePipeline plan={plan} />}
      </div>

      {phase === "title_pitch" && (
        <WorkflowChatStage
          slug={slug}
          guide={guide}
          step="title_pitch"
          initialSubStep="titles"
          stageTitle="第二阶段 · 书名与简介"
          stageHint="点选 AI 给出的书名/简介，继续聊，或自行输入。"
          completeLabel="猛喝一口"
          onComplete={load}
        />
      )}

      {phase === "outline" && (
        <WorkflowChatStage
          slug={slug}
          guide={guide}
          step="outline"
          initialSubStep="outline"
          stageTitle="第三阶段 · 全书大纲"
          stageHint="可多轮提出修改意见；此阶段会同步生成初步卷章，满意后直接开始写作。"
          completeLabel="开始写正文"
          showArtifact
          artifactPath="outline/acts.md"
          confirmAction="dreamwalk"
          confirmStepLabel="开始梦游"
          onConfirmStep={async () => {
            await api.confirmOutline(slug);
          }}
          onComplete={load}
        />
      )}

      {(phase === "drafting" || phase === "review" || phase === "done") && (
        <DraftingWorkspace
          slug={slug}
          guide={guide}
          phase={phase as "drafting" | "review" | "done"}
        />
      )}
    </div>
  );
}
