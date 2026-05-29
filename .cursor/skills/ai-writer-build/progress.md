# Build 进度日志

## 当前焦点

- 收敛错误处理：前端全 toast，后端统一错误日志落盘
- 清理旧流程遗留（`structure` / `confirm_structure` 命令链）
- 手测清单回归（设定→书名简介→大纲→梦游→审校→导出）

## 轮数策略

| 阶段 | 轮数限制 |
|------|----------|
| ① 设定聊天 | AI readiness 判定可推进 + 输入框有内容 |
| ②–⑤ | **不限制**（用户手动确认推进） |

## 开发计划（2026-05-29）

### P0（当前迭代）

- [x] `commands.rs` 增加统一错误包装，减少散落 `map_err(|e| e.to_string())`
- [x] 后端命令错误默认写 `.awa/logs`（含 command 名称与上下文）
- [x] 梦游/浅眠/短暂清醒端到端回归脚本（覆盖流中断、重试、字数提示）
- [x] 日志策略增强：在总量清理外补充按日/按文件数上限策略

### P1（下个迭代）

- [ ] 设置页新增日志入口：打开日志目录、导出日志包
- [x] 清理废弃 workflow 阶段与命令暴露（移除 `confirm_structure` 前后端暴露）
- [ ] 按钮/tooltip 文案统一审校一轮（动作语义一致）

## Backlog — 已实现能力（摘录）

### P0

- [x] 阶段对话持久化 `workflow/chat-{step}.json`
- [x] `workflow_chat` + `context_pack` + 引导者口吻
- [x] 章表 YAML 校验
- [x] 写草稿更新 `status`
- [x] 稿本文件树 `list_chapter_drafts`
- [x] 自动起草单章 + **自动连载全部**
- [x] 卷层级 UI
- [x] 审校阶段 + ContinuityBadge
- [x] **真·打断** `cancel_llm_request` + 流式循环内检查取消标志
- [x] 软打断（忽略过期响应）保留
- [x] 导出 / 打开文件夹
- [x] **任务进度条** `workflow/task-state.json` + UI

### P1

- [x] Anthropic / Google **真流式**（SSE）
- [x] intake / workflow / auto_draft **流式 UI**（`chat-stream` 事件）
- [x] 选引路人即建书 `【日期】未命名` + `ensure_intake_novel` / `save_intake_progress`
- [x] 首页删除书籍 `delete_novel`；打开文件夹 `open_novel_folder`（系统资源管理器）
- [x] 设定中书架项跳回 `/create/{guideId}` 续聊
- [x] 自动连载 `auto_draft_all`
- [x] `run_role_step` 返回 `phase_suggestion`
- [x] `tauri:dev` → `scripts/dev.ps1` → `npm exec tauri dev`

### P2

- [x] 工作台导出全书按钮已恢复（需本机手测确认）

## 新增 Commands

| Command | 用途 |
|---------|------|
| `cancel_llm_request` | 取消进行中的 LLM HTTP |
| `ensure_intake_novel` / `save_intake_progress` / `finalize_settings_chat` | 选引路人建书、自动保存、结束设定 |
| `delete_novel` / `open_novel_folder` | 书架删除、打开本地目录 |
| `get_task_state` | 结构化写作进度 |
| `auto_draft_all` | 连续起草全部待写章 |

## 变更记录

### 2026-05-29（续）— 全 toast + 错误写日志

- 前端移除 `error` 状态文本兜底，统一只走 toast
- `toast.error` 自动调用后端 `log_error_message`，错误落 `.awa/logs`
- 新增命令 `log_error_message`，用于前端错误上报到 Rust 日志

### 2026-05-29（续）— 主链路命令错误封装

- `commands.rs` 新增 `command_error(command, err)`：返回错误前写入后端日志并带 command 名称
- 已覆盖主流程命令：`intake_*`、`finalize_settings_chat`、`workflow_chat`、`auto_draft_*`、`apply_title_pitch`、`confirm_outline`
- 移除 `confirm_structure` 的前后端命令暴露（`lib.rs` / `api.ts` / `novel_flow`）

### 2026-05-29（续）— 全量命令错误封装

- `commands.rs` 中残留 `map_err(|e| e.to_string())` 已清零（全量改为 `command_error`）
- 项目/章节/配置/模型/聊天/审校/文件夹等命令均改为“带 command 标签写日志后返回错误”

### 2026-05-29（续）— 日志淘汰策略增强

- `app_log` 增加按时间淘汰：默认删除 14 天前日志
- 增加按文件数上限淘汰：超过 60 个日志时清理到 45 个以内
- 保留原有按总容量淘汰：超过 80MB 时继续清理到 60MB 以下

### 2026-05-29（续）— 起草链路回归脚本

- 新增 `scripts/drafting-regression.ps1`：支持 `preflight/checklist/all` 三种模式
- 覆盖“浅眠 / 梦游 / 短暂清醒”核心链路的回归步骤与验收预期
- `scripts/dev.ps1` 新增 `drafting-regression` 入口；README 补充命令说明

### 2026-05-29（续）— 写作回退与版本管理

- 新增 `rollback_to_outline`：写作阶段可回退到大纲阶段重写
- 回退时对已写章节执行 `snapshot_latest_drafts_as_v1`（若 `v1` 不存在则补齐）
- 新增稿本版本命令：`list_chapter_versions` / `read_chapter_version` / `delete_chapter_version`
- 写作编辑器新增版本切换与删除功能（按章节）

### 2026-05-29 — 运行日志落盘与清理

- Rust 新增 `app_log` 模块，应用启动自动初始化 `.awa/logs/runtime-*.log`
- 记录运行日志并接入 panic hook（崩溃信息 + backtrace 落盘）
- 启动时按日志目录总大小做清理：超过 80MB 自动删除最旧日志，清理到 60MB 以下
- Tauri 启动失败时写入运行错误日志后再抛出

### 2026-05-28（续 10）— 点单 / 干杯 / 场景

- 文案：选引路人 → **坐下点单**；中断续聊 → **继续点单**
- 阶段确认：**干杯**（啤酒杯 SVG）；卷章后 **开始梦游**（眼罩 SVG）
- 7 种场景背景（酒馆/校园/教堂/废土/林间/夜市/书斋）+ `npm run scenes:backgrounds`（Gemini）

### 2026-05-28（续 9）— 书架与设定聊天体验

- 选引路人 → 立即 `【YYYY-MM-DD】未命名`，对话写入 `intake/conversation.md` + `workflow/settings-chat.json`
- 「稍后继续」回大堂；书架 `settings_chat` 项继续 `/create/{guideId}`
- 首页删除按钮；`open_novel_folder` 修复「打开文件夹」

### 2026-05-28（续 8）— Backlog 收尾

- `cancel` 模块 + 各流式 adapter 支持取消
- `anthropic::chat_stream` / `google::chat_stream`
- intake 草稿、task-state、phase_suggestion
- 前端流式 pending、进度条、自动连载、停止按钮

### 2026-05-28（续 7）— P0 Backlog

（见前）

## 手测清单（本机执行）

- [ ] `npm run tauri:dev` 启动
- [ ] 设置页 Key → 测试连接
- [ ] 选引路人 → 大堂见【日期】未命名 → 聊几句 → 「稍后继续」→ 书架点回对话仍在
- [ ] 设定阶段：AI readiness 达标 + 输入框有内容后「猛喝一口」可用
- [ ] 书名/简介：点选仅填充；「小酌一杯」发送；「猛喝一口」推进；「倒掉」跳过
- [ ] 大纲阶段：确认后直接进入 drafting（无 structure 中间页）
- [ ] 书架删除一本书；工作台「打开文件夹」能打开目录
- [ ] 书名/大纲阶段刷新后对话仍在
- [ ] 自动起草 + 自动连载全部
- [ ] 梦游时显示当前章节与已生成字数，并在每章完成后显示完成状态
- [ ] 写作中点「停止」或「打断并发送」
- [ ] 任意错误提示走 toast，且 `.awa/logs` 有对应错误记录
- [ ] 审校 + 导出全书
