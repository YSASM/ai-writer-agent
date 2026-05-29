import { useEffect, useState } from "react";
import { NavLink, Route, Routes } from "react-router-dom";
import { invoke } from "@tauri-apps/api/core";
import GuideSelectPage from "./pages/GuideSelectPage";
import HomePage from "./pages/HomePage";
import IntakePage from "./pages/IntakePage";
import NovelPage from "./pages/NovelPage";
import SettingsPage from "./pages/SettingsPage";
import { useSceneBackground } from "./hooks/useSceneBackground";

export default function App() {
  const [health, setHealth] = useState("…");
  const { sceneId, setSceneId } = useSceneBackground();

  useEffect(() => {
    invoke<{ ok: boolean; version: string }>("health_check")
      .then((h) => setHealth(h.ok ? `OK · ${h.version}` : "error"))
      .catch((e) => setHealth(String(e)));
  }, []);

  useEffect(() => {
    const describeButtonAction = (label: string) => {
      const t = label.replace(/\s+/g, "");
      if (t.includes("小酌一杯")) return "发送当前输入内容";
      if (t.includes("猛喝一口")) return "确认当前选择并进入下一步";
      if (t.includes("开始梦游")) return "完成当前阶段并进入写作流程";
      if (t.includes("倒掉")) return "跳过当前候选并进入下一步";
      if (t.includes("回到底部")) return "跳转到最新一条输出";
      if (t.includes("短暂清醒")) return "中断当前 AI 生成任务";
      if (t.includes("梦游")) return "从空章节开始自动连载";
      if (t.includes("浅眠")) return "对当前章节执行起草或重写";
      if (t.includes("换张菜单")) return "跳过当前问题并请求一个新问题";
      if (t.includes("稍后继续")) return "保存当前进度并返回吧台";
      if (t.includes("坐下点单")) return "新建一本书并进入设定对话";
      if (t.includes("继续点单")) return "继续当前书的设定对话";
      if (t.includes("打开文件夹")) return "在系统资源管理器中打开项目目录";
      if (t.includes("导出全书")) return "导出当前小说为完整文件";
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

    const applyButtonTooltips = () => {
      const buttons = document.querySelectorAll("button");
      buttons.forEach((btn) => {
        const existing = btn.getAttribute("title");
        if (existing && existing.trim()) return;
        const fromData = btn.getAttribute("data-tooltip")?.trim();
        const fromAria = btn.getAttribute("aria-label")?.trim();
        const fromText = btn.textContent?.replace(/\s+/g, " ").trim();
        const label = fromData || fromAria || fromText;
        if (!label) return;
        btn.setAttribute("title", describeButtonAction(label));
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
