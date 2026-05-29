import { useEffect, useRef, useState } from "react";

export function useLazyMessageWindow<T>(
  items: T[],
  tailDeps: ReadonlyArray<unknown> = [],
  pageSize = 80,
) {
  const [followLatest, setFollowLatest] = useState(true);
  const [freezeAtCount, setFreezeAtCount] = useState<number | null>(null);
  const [historyPages, setHistoryPages] = useState(1);
  const scrollRef = useRef<HTMLDivElement | null>(null);

  const liveCount = items.length;
  const fixedCount = Math.min(freezeAtCount ?? liveCount, liveCount);
  const renderEnd = followLatest ? liveCount : fixedCount;
  const renderStart = Math.max(0, renderEnd - historyPages * pageSize);
  const renderedItems = items.slice(renderStart, renderEnd);

  useEffect(() => {
    if (!followLatest) return;
    const el = scrollRef.current;
    if (!el) return;
    el.scrollTop = el.scrollHeight;
  }, [followLatest, liveCount, ...tailDeps]);

  function onScroll() {
    const el = scrollRef.current;
    if (!el) return;
    const nearBottom = el.scrollTop + el.clientHeight >= el.scrollHeight - 24;
    if (nearBottom) {
      if (!followLatest) {
        setFollowLatest(true);
        setFreezeAtCount(null);
        setHistoryPages(1);
      }
    } else if (followLatest) {
      setFollowLatest(false);
      setFreezeAtCount(liveCount);
      setHistoryPages(1);
    }
    if (el.scrollTop <= 8) {
      const visibleCount = followLatest ? liveCount : fixedCount;
      const maxPages = Math.max(1, Math.ceil(visibleCount / pageSize));
      setHistoryPages((p) => Math.min(maxPages, p + 1));
    }
  }

  function scrollToBottom() {
    setFollowLatest(true);
    setFreezeAtCount(null);
    setHistoryPages(1);
    const el = scrollRef.current;
    if (el) el.scrollTop = el.scrollHeight;
  }

  return {
    scrollRef,
    followLatest,
    renderStart,
    renderedItems,
    onScroll,
    scrollToBottom,
  };
}

