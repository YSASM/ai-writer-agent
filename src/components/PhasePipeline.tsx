import type { PhasePlan } from "../lib/types";

type Props = {
  plan: PhasePlan;
  onAdvance?: () => void;
  advancing?: boolean;
};

export default function PhasePipeline({ plan, onAdvance, advancing }: Props) {
  const currentIdx = plan.steps.findIndex((s) => s.id === plan.phase);

  return (
    <div className="phase-pipeline">
      <div className="phase-steps" role="list">
        {plan.steps.map((step, i) => {
          const state =
            i < currentIdx ? "done" : i === currentIdx ? "current" : "upcoming";
          return (
            <div
              key={step.id}
              className={`phase-step phase-step-${state}`}
              role="listitem"
              title={step.id}
            >
              <span className="phase-dot" />
              <span className="phase-label">{step.label}</span>
            </div>
          );
        })}
      </div>
      <div className="phase-detail">
        <p className="phase-current">
          当前：<strong>{plan.label}</strong>
        </p>
        <p className="muted phase-hint">{plan.hint}</p>
        {plan.next_phase && onAdvance && (
          <button type="button" className="secondary" onClick={onAdvance} disabled={advancing}>
            {advancing ? "更新中…" : `进入「${phaseLabel(plan.next_phase)}」阶段`}
          </button>
        )}
      </div>
    </div>
  );
}

function phaseLabel(id: string) {
  const map: Record<string, string> = {
    title_pitch: "书名简介",
    outline: "大纲",
    drafting: "写作",
    review: "审校",
    done: "完成",
  };
  return map[id] ?? id;
}
