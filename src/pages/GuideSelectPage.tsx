import { useEffect, useMemo, useState } from "react";
import { Link } from "react-router-dom";
import GuidePortrait from "../components/GuidePortrait";
import { useToast } from "../context/ToastContext";
import { api } from "../lib/api";
import type { GuideInfo } from "../lib/types";

function GuideCard({ g }: { g: GuideInfo }) {
  return (
    <Link
      to={`/create/${g.id}`}
      className={`guide-card${g.universal ? " guide-card-universal" : ""}`}
      style={{ ["--guide-accent" as string]: g.accent }}
    >
      <div className="guide-card-frame">
        <GuidePortrait guide={g} />
      </div>
      <div className="guide-card-body">
        {g.universal && (
          <span className="guide-universal-badge">文风未定？</span>
        )}
        <span className="guide-style-tag">{g.style_label}</span>
        <h3>{g.name}</h3>
        <p className="guide-title">
          {g.species} · {g.title}
        </p>
        <p className="muted guide-hint">{g.style_hint}</p>
      </div>
    </Link>
  );
}

export default function GuideSelectPage() {
  const [guides, setGuides] = useState<GuideInfo[]>([]);
  const toast = useToast();

  useEffect(() => {
    api
      .listGuides()
      .then(setGuides)
      .catch((e) => {
        toast.error(String(e));
      });
  }, [toast]);

  const { universal, specialists } = useMemo(() => {
    const u = guides.filter((g) => g.universal);
    const s = guides.filter((g) => !g.universal);
    return { universal: u, specialists: s };
  }, [guides]);

  return (
    <div className="tavern-page guide-select-page">
      <header className="tavern-hero">
        <p className="tavern-eyebrow">文字酒馆 · 坐下点单</p>
        <h2>今晚想写什么味道的故事？</h2>
        <p className="muted">
          点选立绘即坐下点单，会登记为【今日日期】未命名并自动保存对话；中断后回吧台点「继续点单」。
          若还不确定题材，或世界观有点怪，可以先找乱流向导墨墨。
        </p>
        <Link to="/" className="back-link">
          ← 回吧台
        </Link>
      </header>
      {universal.length > 0 && (
        <section className="guide-section">
          <h3 className="guide-section-title">全文风罗盘</h3>
          <div className="guide-grid guide-grid-featured">
            {universal.map((g) => (
              <GuideCard key={g.id} g={g} />
            ))}
          </div>
        </section>
      )}

      <section className="guide-section">
        <h3 className="guide-section-title">专精一种文风</h3>
        <div className="guide-grid">
          {specialists.map((g) => (
            <GuideCard key={g.id} g={g} />
          ))}
        </div>
      </section>
    </div>
  );
}
