import { useCallback, useEffect, useState } from "react";

import { Link, useNavigate } from "react-router-dom";

import { useToast } from "../context/ToastContext";
import { api } from "../lib/api";

import type { NovelSummary } from "../lib/types";



const PHASE_LABEL: Record<string, string> = {

  settings_chat: "点单中",

  title_pitch: "书名简介",

  outline: "大纲",

  drafting: "写作",

  review: "审校",

  done: "完成",

};



export default function HomePage() {

  const navigate = useNavigate();
  const toast = useToast();

  const [novels, setNovels] = useState<NovelSummary[]>([]);

  const [deleting, setDeleting] = useState<string | null>(null);



  const refresh = useCallback(() => {

    api

      .listNovelSummaries()

      .then(setNovels)

      .catch((e) => {
        toast.error(String(e));
      });

  }, [toast]);



  useEffect(() => {

    refresh();

  }, [refresh]);



  async function deleteNovel(slug: string, title: string) {

    if (

      !window.confirm(

        `确定删除《${title}》？\n本地 novels/${slug} 文件夹将被永久删除，无法恢复。`,

      )

    ) {

      return;

    }

    setDeleting(slug);

    try {

      await api.deleteNovel(slug);

      refresh();
      toast.success(`已删除《${title}》`);

    } catch (e) {
      toast.error(String(e));

    } finally {

      setDeleting(null);

    }

  }



  function novelLink(n: NovelSummary) {

    if (n.phase === "settings_chat" && n.guide_id) {

      return `/create/${n.guide_id}?slug=${encodeURIComponent(n.slug)}`;

    }

    return `/novel/${n.slug}`;

  }



  function isOrdering(n: NovelSummary) {

    return n.phase === "settings_chat";

  }



  return (

    <div className="home-grid">

      <div className="card tavern-panel create-cta">

        <p className="tavern-eyebrow">新客入座</p>

        <h2>写一本新书</h2>

        <p className="muted">

          在吧台旁坐下点单——会立刻登记为【日期】未命名，对话自动保存；中断后从书架「继续点单」。

        </p>

        <button type="button" onClick={() => navigate("/create")}>

          坐下点单

        </button>

      </div>

      <div className="card tavern-panel">

        <h2>小说项目</h2>

        {novels.length > 0 ? (

          <ul className="novel-list novel-list-rich">

            {novels.map((n) => (

              <li key={n.slug} className="novel-list-row">

                <Link to={novelLink(n)} className="novel-list-item">

                  <span className="novel-list-title">{n.title}</span>

                  <span className="muted novel-list-meta">

                    {PHASE_LABEL[n.phase] ?? n.phase}

                    {n.genre ? ` · ${n.genre}` : ""}

                  </span>

                  {isOrdering(n) && n.guide_id && (

                    <span className="novel-continue-badge">继续点单</span>

                  )}

                </Link>

                <button

                  type="button"

                  className="secondary novel-delete-btn"

                  disabled={deleting === n.slug}

                  onClick={(e) => {

                    e.preventDefault();

                    e.stopPropagation();

                    void deleteNovel(n.slug, n.title);

                  }}

                  title="删除此书"

                >

                  {deleting === n.slug ? "删除中…" : "删除"}

                </button>

              </li>

            ))}

          </ul>

        ) : (

          <p className="muted">还没有项目，从左边坐下点单第一本吧。</p>

        )}

      </div>

    </div>

  );

}

