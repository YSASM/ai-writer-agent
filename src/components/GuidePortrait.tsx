import { useState } from "react";
import type { GuideInfo } from "../lib/types";

type Props = {
  guide: Pick<GuideInfo, "portrait" | "portrait_fallback" | "name" | "accent">;
  className?: string;
  alt?: string;
};

export default function GuidePortrait({ guide, className = "", alt }: Props) {
  const [src, setSrc] = useState(guide.portrait);

  return (
    <img
      className={`guide-portrait ${className}`.trim()}
      src={src}
      alt={alt ?? guide.name}
      style={{ ["--guide-accent" as string]: guide.accent }}
      onError={() => {
        if (src !== guide.portrait_fallback) {
          setSrc(guide.portrait_fallback);
        }
      }}
    />
  );
}
