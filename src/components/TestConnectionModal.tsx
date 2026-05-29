import { useEffect, useState } from "react";

export type TestStepStatus = "pending" | "active" | "done" | "error";

export interface TestProgressStep {
  id: string;
  label: string;
  status: TestStepStatus;
}

type Props = {
  open: boolean;
  title: string;
  subtitle?: string;
  steps: TestProgressStep[];
  done: boolean;
  ok?: boolean;
  resultMessage?: string;
  waitCountdown?: number | null;
  onClose: () => void;
};

export default function TestConnectionModal({
  open,
  title,
  subtitle,
  steps,
  done,
  ok,
  resultMessage,
  waitCountdown = null,
  onClose,
}: Props) {
  const [displayCountdown, setDisplayCountdown] = useState<number | null>(null);

  const waitActive = steps.some((s) => s.id === "wait" && s.status === "active");

  useEffect(() => {
    if (!open || done || !waitActive || waitCountdown == null) {
      setDisplayCountdown(null);
      return;
    }
    setDisplayCountdown(waitCountdown);
  }, [open, done, waitActive, waitCountdown]);

  useEffect(() => {
    if (
      !open ||
      done ||
      !waitActive ||
      displayCountdown == null ||
      displayCountdown <= 0
    ) {
      return;
    }
    const timer = window.setInterval(() => {
      setDisplayCountdown((c) => (c != null && c > 0 ? c - 1 : c));
    }, 1000);
    return () => window.clearInterval(timer);
  }, [open, done, waitActive, displayCountdown]);

  if (!open) return null;

  return (
    <div
      className="test-modal-backdrop"
      role="dialog"
      aria-modal="true"
      aria-labelledby="test-modal-title"
      aria-busy={!done}
    >
      <div className="test-modal card tavern-panel">
        <h3 id="test-modal-title">{title}</h3>
        {subtitle && <p className="muted test-modal-subtitle">{subtitle}</p>}

        <ol className="test-modal-steps">
          {steps.map((step) => (
            <li
              key={step.id}
              className={`test-modal-step test-modal-step-${step.status}`}
            >
              <span className="test-modal-step-icon" aria-hidden>
                {step.status === "done" && "✓"}
                {step.status === "error" && "✕"}
                {step.status === "active" && "…"}
                {step.status === "pending" && "○"}
              </span>
              <span>
                {step.id === "wait" && step.status === "active"
                  ? "等待模型回复"
                  : step.label}
              </span>
            </li>
          ))}
        </ol>

        {!done && waitActive && displayCountdown != null && (
          <p className="test-modal-countdown" aria-live="polite">
            剩余{" "}
            <strong className="test-modal-countdown-num">{displayCountdown}</strong>{" "}
            秒
            {displayCountdown === 0 && (
              <span className="muted"> · 即将判定超时</span>
            )}
          </p>
        )}

        {done && resultMessage && (
          <p
            className={
              ok === false ? "error test-modal-result" : "test-modal-result"
            }
          >
            {resultMessage}
          </p>
        )}

        {!done && !waitActive && (
          <p className="muted test-modal-hint">测试进行中，请稍候…</p>
        )}

        {done && (
          <div className="test-modal-actions">
            <button type="button" onClick={onClose}>
              关闭
            </button>
          </div>
        )}
      </div>
    </div>
  );
}
