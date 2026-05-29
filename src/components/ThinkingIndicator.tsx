type Props = {
  text: string;
  className?: string;
};

/** Cursor 风格的流动高光加载文案 */
export default function ThinkingIndicator({ text, className = "" }: Props) {
  return (
    <p
      className={`thinking-indicator ${className}`.trim()}
      role="status"
      aria-live="polite"
      aria-busy="true"
    >
      <span className="thinking-indicator-shine" aria-hidden>
        {text}
      </span>
      <span className="thinking-indicator-dots" aria-hidden>
        <span className="thinking-dot" />
        <span className="thinking-dot" />
        <span className="thinking-dot" />
      </span>
    </p>
  );
}
