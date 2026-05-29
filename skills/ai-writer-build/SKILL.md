---
name: ai-writer-build
description: >-
  Build and extend the ai-writer-agent Tauri desktop app: pure client, user API
  keys, multi-provider LLM, novels/ file layout, role skills. Use when
  implementing features, continuing unfinished work, onboarding a new agent, or
  asking what to do next in this repo.
---

# AI Writer Agent — Build Skill

**先读 [progress.md](progress.md)**（含当前开发计划与手测清单），再动手。完成项：`- [ ]` → `- [x]`。

## 产品约束

- 纯客户端，无自有业务服务端
- LLM：用户 API Key，直连厂商（`skills/_shared/llm-providers.md`）
- 稿件：`novels/<slug>/`（`skills/_shared/project-layout.md`）
- 角色语义：`skills/novel-*/`；建书引导：`skills/novel-intake/` + `skills/guides/`

## 创作流水线（当前产品）

```text
① 设定聊天 (/create/:guideId)
   → 首问固定（世界观+主角）；之后 AI 逐问
   → AI 判断“信息是否足够进入下一阶段”，且输入框有内容时可点「猛喝一口」
   → 结束后写入 intake/ + bible/，meta.phase = title_pitch

② 书名简介 (title_pitch)
   → 书名/简介点选不触发自动思考，仅填充输入
   → 「小酌一杯」发送，「猛喝一口」确认推进，「倒掉」跳过当前子步骤

③ 大纲 (outline)
   → 生成并维护 outline/acts.md + outline/chapters.yaml
   → 点击「开始梦游」后直接进入 drafting（不再单独 structure 阶段）

④ 正文 (drafting)
   → 支持浅眠（单章）/梦游（自动连载空章）
   → 每章结束自动：生成摘要 + 一致性审校（基于摘要与大纲）
   → 左侧章节树 + TODO 角标；右侧固定高度任务流（懒加载/隐藏滚动条）

⑤ 审校与收尾 (review/done)
   → 审校结果结构化保存，可继续修订并导出
```

**默认不设最少轮数**；由用户显式按钮推进阶段。

## 技术栈

| 层 | 选型 |
|----|------|
| 壳 | Tauri 2 |
| UI | React 19 + TypeScript + Vite（[frontend.md](frontend.md)） |
| 核心 | Rust：`llm`, `workflow`, `project`, `prompt`, `intake`, **`novel_flow`**, `guides`, `config`, `secrets` |
| 配置 | 用户目录 `llm-config.yaml` + keyring |

## 仓库结构

```
ai-writer-agent/
  skills/                   # 角色 skill + guides + ai-writer-build
  novels/<slug>/            # 稿件
  src/                      # React
  src-tauri/src/            # Rust
  scripts/dev.ps1           # tauri-dev / cargo check（加载 D:\env）
```

## 实现状态与开发计划

### 已完成基线（Core）
- [x] build-skill、AGENTS.md、D:\env\rust、Node 22
- [x] Tauri 2 + React + 路由
- [x] commands 清单（[architecture.md](architecture.md)）
- [x] `intake` / `novel_flow` 模块
- [x] openai_compat / anthropic / google 流式 SSE
- [x] `cancel_llm_request` 取消 in-flight 请求
- [x] 预设 Provider 列表式添加 Key + 测试连接
- [x] `create_novel` / meta / chapters / `write_draft` / `export_novel`
- [x] `intake_next_question` / `finalize_intake_settings` / `commit_intake`
- [x] `workflow_chat` + `get_workflow_session`（`workflow/chat-{step}.json`）
- [x] `workflow_chat` 接 `prompt::build_system_prompt` + 引导者口吻
- [x] `apply_title_pitch` / `confirm_outline`
- [x] `auto_draft_chapter`、章表 YAML 校验（含 premise 兼容反序列化）、写草稿更新 status
- [x] continuity + review 模式 UI
- [x] `IntakePage`（AI readiness 解锁猛喝一口）
- [x] `WorkflowChatStage`（会话恢复 + 持久化）
- [x] `DraftingWorkspace`（卷分组、稿本树、自动起草、软打断、审校）
- [x] 导出全书 / 打开文件夹 / 进入审校
- [x] 自动连载 `auto_draft_all`；任务进度条；按钮提示统一
- [x] 全局 toast 化提示 + 猪脑过载重试机制
- [x] `.awa/logs` 运行日志与超限清理

### 下一阶段计划（vNext）
- [ ] P0: `commands.rs` 统一错误封装（返回前自动日志落盘，减少 `map_err(|e| e.to_string())` 重复）
- [ ] P0: 补一套“梦游/浅眠/短暂清醒”端到端回归脚本（覆盖流中断、重试、章节状态）
- [ ] P0: 日志策略增强（按天分片或 max-files 策略）并补说明页入口
- [ ] P1: 设置页增加日志入口（打开日志目录/导出日志包）
- [ ] P1: workflow 命令面收敛（移除/隐藏废弃 `confirm_structure` 调用链）
- [ ] P1: 关键路径手测全绿后，补一轮 UI 文案一致性收口

## 关键 Tauri Commands（五段相关）

| Command | 用途 |
|---------|------|
| `intake_next_question` | 设定聊天：AI 下一问 |
| `finalize_intake_settings` | 结束设定：收束 JSON |
| `workflow_chat` | 书名/简介/大纲阶段 AI 回复 + options |
| `apply_title_pitch` | 定稿书名简介 → `outline` |
| `confirm_outline` | → `drafting` |
| `cancel_llm_request` | 取消当前 LLM 请求 |
| `run_role_step` | 正文 LLM + `phase_suggestion` |
| `auto_draft_chapter` / `auto_draft_all` | 自动起草 |
| `intake_check_readiness` | 设定阶段 AI 就绪判断 |
| `get_task_state` | 写作进度 |
| `write_project_file` / `read_task_log` | 任务日志 |
| `log_error_message` | 前端 toast 错误写入后端日志 |

## 本机环境

```powershell
. .\scripts\env\activate-dev.ps1
.\scripts\dev.ps1 check
npm run tauri:dev
```

**reqwest** 使用 `native-tls`（Windows 勿改回 rustls-tls）。

## 给未来 Agent

1. 改 UI → `src/`；新 command → `commands.rs` + `lib.rs` + `src/lib/api.ts`
2. 做 Backlog 前先读 progress.md **Backlog** 表，避免重复造轮子
3. 轮数限制：默认不加；设定阶段靠 AI readiness 判断是否可推进
4. 阶段推进靠各 Stage 的确认按钮，不要用 `advance_novel_phase` 跳过用户确认（除非明确需求）
5. 用户已明确：新功能不做旧数据兼容优先策略，按当前数据结构推进
