import { useEffect, useRef, useState } from "react";
import { NavLink, Route, Routes, useLocation } from "react-router-dom";
import { invoke } from "@tauri-apps/api/core";
import GuideSelectPage from "./pages/GuideSelectPage";
import HomePage from "./pages/HomePage";
import IntakePage from "./pages/IntakePage";
import NovelPage from "./pages/NovelPage";
import SettingsPage from "./pages/SettingsPage";
import { useSceneBackground } from "./hooks/useSceneBackground";
import { api } from "./lib/api";

function describePage(pathname: string): string {
  if (pathname === "/") return "吧台 / 书架";
  if (pathname === "/create") return "选择引路人";
  if (pathname.startsWith("/create/")) return "设定聊天";
  if (pathname.startsWith("/novel/")) return "小说工作台";
  if (pathname === "/settings") return "设置 / 杂物间";
  return pathname;
}

export default function App() {
  const [health, setHealth] = useState("…");
  const { sceneId, setSceneId } = useSceneBackground();
  const location = useLocation();
  const lastClickRef = useRef<{ text: string; at: number }>({ text: "", at: 0 });

  useEffect(() => {
    invoke<{ ok: boolean; version: string }>("health_check")
      .then((h) => setHealth(h.ok ? `OK · ${h.version}` : "error"))
      .catch((e) => setHealth(String(e)));
  }, []);

  // 记录进入了哪个页面
  useEffect(() => {
    const path = location.pathname + (location.search || "");
    void api
      .logAction("page", `${describePage(location.pathname)} (${path})`)
      .catch(() => void 0);
  }, [location.pathname, location.search]);

  // 记录用户点击了哪个按钮 / 导航
  useEffect(() => {
    const onClick = (e: MouseEvent) => {
      const target = e.target as HTMLElement | null;
      if (!target) return;
      const el = target.closest(
        "button, a, [role='button']",
      ) as HTMLElement | null;
      if (!el) return;
      const label =
        el.getAttribute("aria-label")?.trim() ||
        el.getAttribute("data-tooltip")?.trim() ||
        el.textContent?.replace(/\s+/g, " ").trim() ||
        el.getAttribute("title")?.trim() ||
        "(无文字)";
      const now = Date.now();
      // 去抖：同一文字 400ms 内只记一次
      if (
        lastClickRef.current.text === label &&
        now - lastClickRef.current.at < 400
      ) {
        return;
      }
      lastClickRef.current = { text: label, at: now };
      const tag = el.tagName.toLowerCase();
      void api
        .logAction("click", `[${tag}] ${label} @ ${window.location.hash || window.location.pathname}`)
        .catch(() => void 0);
    };
    document.addEventListener("click", onClick, true);
    return () => document.removeEventListener("click", onClick, true);
  }, []);

  useEffect(() => {
    const describeButtonAction = (label: string) => {
      const t = label.replace(/\s+/g, "");
      if (t.includes("小酌一杯")) return "发送当前输入内容";
      if (t.includes("猛喝一口")) return "确认当前选择并进入下一步";
      if (t.includes("开始梦游")) return "完成当前阶段并进入写作流程";
      if (t.includes("倒掉")) return "跳过当前候选并进入下一步";
      if (t.includes("回到底部")) return "跳转到最新一条输出";
      if (t.includes("短暂清醒") || t.includes("梦中惊醒"))
        return "立即中断当前 AI 生成任务";
      if (t.includes("延迟苏醒")) return "本章写完后停止后续章节";
      if (t.includes("梦游")) return "从空章节开始自动连载";
      if (t.includes("浅眠")) return "对当前章节执行起草或重写";
      if (t.includes("换张菜单")) return "跳过当前问题并请求一个新问题";
      if (t.includes("稍后继续")) return "保存当前进度并返回吧台";
      if (t.includes("坐下点单")) return "新建一本书并进入设定对话";
      if (t.includes("继续点单")) return "继续当前书的设定对话";
      if (t.includes("打开文件夹") || t.includes("梦境源头"))
        return "在系统资源管理器中打开项目目录";
      if (t.includes("导出全书") || t.includes("梦境析出")) return "导出小说";
      if (t.includes("梦境重构"))
        return "回到大纲阶段重写，并把当前正文归档为版本";
      if (t.includes("结构重编"))
        return "归档当前目录与正文，基于大纲重新生成章节目录";
      if (t.includes("进入审校阶段")) return "切换到审校阶段";
      if (t.includes("保存草稿")) return "保存当前章节草稿";
      if (t.includes("返回聊天")) return "退出编辑并返回任务日志";
      if (t.includes("打断并发送")) return "中断当前生成并发送这条新消息";
      if (t === "发送" || t.includes("发送测试消息")) return "发送当前输入消息";
      if (t.includes("确认写入草稿")) return "将最近一条助手输出写入草稿文件";
      if (t.includes("保存审校JSON")) return "保存最新审校结果为 JSON 文件";
      if (t.includes("删除")) return "删除当前条目";
      if (t === "×" || t.includes("关闭")) return "关闭当前内容";
      return "执行当前操作";
    };

    // 按语义统一同名/同类按钮的配色（只增类、不动 React 受控类）。
    const classifyButtonColor = (label: string): string | null => {
      const t = label.replace(/\s+/g, "");
      // 立即中断 / 销毁性操作 —— 红
      if (
        /(梦中惊醒|短暂清醒|打断并发送|删除|删除版本|结构重编|梦境重构)/.test(t)
      ) {
        return "tav-btn-danger";
      }
      // 软停止 / 跳过 —— 琥珀警示
      if (/(延迟苏醒|本章完成后停止|倒掉|换张菜单)/.test(t)) {
        return "tav-btn-caution";
      }
      return null;
    };

    const applyButtonTooltips = () => {
      const buttons = document.querySelectorAll("button");
      buttons.forEach((btn) => {
        const fromData = btn.getAttribute("data-tooltip")?.trim();
        const fromAria = btn.getAttribute("aria-label")?.trim();
        const fromText = btn.textContent?.replace(/\s+/g, " ").trim();
        const label = fromData || fromAria || fromText;

        const existing = btn.getAttribute("title");
        if (label && !(existing && existing.trim())) {
          btn.setAttribute("title", describeButtonAction(label));
        }

        // 统一配色：TavernActionButton 有自己的金色风格，跳过。
        if (label && !btn.classList.contains("tavern-action-btn")) {
          const color = classifyButtonColor(label);
          if (
            color &&
            !btn.classList.contains(color)
          ) {
            btn.classList.remove("tav-btn-danger", "tav-btn-caution");
            btn.classList.add(color);
          }
        }
      });
    };
    applyButtonTooltips();
    const observer = new MutationObserver(() => applyButtonTooltips());
    observer.observe(document.body, {
      childList: true,
      subtree: true,
      characterData: true,
      attributes: true,
      attributeFilter: ["aria-label", "data-tooltip", "title"],
    });
    return () => observer.disconnect();
  }, []);

  return (
    <div className="layout tavern-layout" data-scene={sceneId}>
      <header className="header tavern-header">
        <div className="header-brand">
          <span className="header-lantern" aria-hidden>
            🏮
          </span>
          <h1>文字酒馆</h1>
          <span className="header-sub">AI Writer Agent</span>
        </div>
        <span className="badge">{health}</span>
      </header>
      <nav className="nav tavern-nav">
        <NavLink to="/" end>
          吧台
        </NavLink>
        <NavLink to="/settings">杂物间</NavLink>
      </nav>
      <main className="main tavern-main">
        <Routes>
          <Route path="/" element={<HomePage />} />
          <Route path="/create" element={<GuideSelectPage />} />
          <Route path="/create/:guideId" element={<IntakePage />} />
          <Route path="/novel/:slug" element={<NovelPage />} />
          <Route
            path="/settings"
            element={
              <SettingsPage sceneId={sceneId} onSceneChange={setSceneId} />
            }
          />
        </Routes>
      </main>
      <footer className="tavern-footer">
        <p className="muted tavern-footer-tag">
          动物拟人引路人 · 边聊边写 · 稿本仅存本机
        </p>
      </footer>
    </div>
  );
}
