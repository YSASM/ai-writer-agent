import { SCENE_OPTIONS, type SceneId } from "../lib/sceneBackgrounds";

type Props = {
  sceneId: SceneId;
  onChange: (id: SceneId) => void;
  compact?: boolean;
};

export default function SceneBackgroundPicker({
  sceneId,
  onChange,
  compact = false,
}: Props) {
  return (
    <div
      className={`scene-picker${compact ? " scene-picker-compact" : ""}`}
      role="group"
      aria-label="场景背景"
    >
      {!compact && <span className="scene-picker-label">场景背景</span>}
      <div className="scene-picker-options">
        {SCENE_OPTIONS.map((s) => (
          <button
            key={s.id}
            type="button"
            className={`scene-chip scene-chip-${s.id}${sceneId === s.id ? " scene-chip-active" : ""}`}
            title={s.hint}
            aria-pressed={sceneId === s.id}
            onClick={() => onChange(s.id)}
          >
            <span className="scene-chip-name">{s.label}</span>
            {!compact && (
              <span className="scene-chip-hint muted">{s.hint}</span>
            )}
          </button>
        ))}
      </div>
    </div>
  );
}
