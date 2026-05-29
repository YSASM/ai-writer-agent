type Props = {
  guideName: string;
  onRetry: () => void;
  disabled?: boolean;
};

/** 出题失败时，在问题位置展示重试 */
export default function GuideBrainOverloadRetry({
  guideName,
  onRetry,
  disabled = false,
}: Props) {
  return (
    <div className="msg msg-guide msg-guide-retry" role="alert">
      <strong>{guideName}</strong>
      <p className="guide-retry-line">
        {guideName}当前猪脑过载，是否
        <button
          type="button"
          className="guide-retry-link"
          onClick={onRetry}
          disabled={disabled}
        >
          继续思考
        </button>
      </p>
    </div>
  );
}
