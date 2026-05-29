import { useEffect, useState } from "react";
import { api } from "../lib/api";
import type { ContinuityReview } from "../lib/types";

type Props = {
  slug: string;
  chapterId: string;
  refreshKey?: number;
};

export default function ContinuityBadge({ slug, chapterId, refreshKey }: Props) {
  const [review, setReview] = useState<ContinuityReview | null>(null);

  useEffect(() => {
    api
      .getContinuityReview(slug, chapterId)
      .then(setReview)
      .catch(() => setReview(null));
  }, [slug, chapterId, refreshKey]);

  if (!review) return null;

  const errors = review.issues.filter((i) =>
    i.severity.toLowerCase().includes("error"),
  ).length;

  return (
    <div
      className={`continuity-badge ${review.passed ? "continuity-pass" : "continuity-fail"}`}
    >
      <strong>{review.passed ? "审校通过" : `审校未通过 · ${errors} 个 error`}</strong>
      {review.summary && <p className="muted">{review.summary}</p>}
    </div>
  );
}
