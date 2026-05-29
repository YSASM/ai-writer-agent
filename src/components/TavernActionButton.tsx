import type { ButtonHTMLAttributes, ReactNode } from "react";
import { BeerMugIcon, SleepMaskIcon } from "./icons/TavernIcons";

export type TavernActionVariant = "cheers" | "dreamwalk" | "plain";

type Props = ButtonHTMLAttributes<HTMLButtonElement> & {
  variant?: TavernActionVariant;
  children: ReactNode;
};

export default function TavernActionButton({
  variant = "plain",
  children,
  className = "",
  ...rest
}: Props) {
  const variantClass =
    variant === "cheers"
      ? "tavern-action-cheers"
      : variant === "dreamwalk"
        ? "tavern-action-dreamwalk"
        : "";

  const describeAction = (label: string) => {
    const t = label.replace(/\s+/g, "");
    if (t.includes("小酌一杯")) return "发送当前输入内容";
    if (t.includes("猛喝一口")) return "确认当前选择并进入下一步";
    if (t.includes("开始梦游")) return "完成当前阶段并进入写作流程";
    if (t.includes("倒掉")) return "跳过当前候选并进入下一步";
    if (t.includes("短暂清醒")) return "中断当前 AI 生成任务";
    if (t.includes("梦游")) return "从空章节开始自动连载";
    if (t.includes("浅眠")) return "对当前章节执行起草或重写";
    return "执行当前操作";
  };

  const childText =
    typeof children === "string" ? children.trim() : undefined;
  const finalTitle =
    (typeof rest.title === "string" && rest.title.trim()) ||
    (childText ? describeAction(childText) : undefined);

  return (
    <button
      type="button"
      className={`tavern-action-btn ${variantClass} ${className}`.trim()}
      {...rest}
      title={finalTitle}
    >
      {variant === "cheers" && (
        <BeerMugIcon className="tavern-action-icon" title="啤酒杯" />
      )}
      {variant === "dreamwalk" && (
        <SleepMaskIcon className="tavern-action-icon" title="眼罩" />
      )}
      <span className="tavern-action-label">{children}</span>
    </button>
  );
}
