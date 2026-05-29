type Props = {
  guideName: string;
  onRetry: () => void;
  disabled?: boolean;
};

/** 生成下一问失败时，在引路人问题位显示重试 */
export default function IntakeQuestionRetry({
  guideName,
  onRetry,
  disabled = false,
}: Props) {
  return (
    <div className="msg msg-guide intake-question-retry">
      <strong>{guideName}</strong>
      <p className="intake-retry-line">
        {guideName}当前猪脑过载，是否
        <button
          type="button"
          className="intake-retry-link"
          onClick={onRetry}
          disabled={disabled}
        >
          继续思考
        </button>
      </p>
    </div>
  );
}
