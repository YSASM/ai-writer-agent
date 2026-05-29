# 架构参考

## 运行时数据流

```mermaid
sequenceDiagram
  participant UI as React UI
  participant TC as Tauri Commands
  participant WF as workflow/engine
  participant PB as prompt/builder
  participant LLM as llm adapters
  participant FS as novels/

  UI->>TC: run_role_step(skill_id, slug, input)
  TC->>WF: execute
  WF->>PB: build(skill_id, slug, context)
  PB->>FS: read meta, bible, scenes...
  PB-->>WF: messages[]
  WF->>LLM: chat_stream(profile)
  LLM-->>UI: SSE chunks via events
  WF->>FS: write draft (after approved)
```

## Tauri Commands

| Command | 用途 |
|---------|------|
| `get_app_paths` | 用户数据目录、novels 根路径 |
| `list_novels` / `list_novel_summaries` | 扫描书架 |
| `create_novel` | 初始化目录树 + meta.yaml |
| `get_novel_workspace` | meta + guide + phase_plan |
| **五段流水线** | |
| `intake_next_question` | ① 设定：AI 下一问（仅本阶段有最少 10 轮用户回答） |
| `finalize_intake_settings` / `commit_intake` | ① 收束设定并建书 → `title_pitch` |
| `workflow_chat` | ②③④ AI 聊天 + options + 写 outline 文件 |
| `apply_title_pitch` / `confirm_outline` / `confirm_structure` | 阶段确认推进 |
| `read_task_log` / `write_project_file` | ⑤ 任务日志 |
| **通用** | |
| `run_role_step` | 执行 novel-* 角色（context_pack，可流式） |
| `write_draft` / `read_chapter_preview` / `export_novel` | 稿本 IO |
| `load_llm_config` / `add_api_key` / `test_provider` | 配置与 Key |
| `chat_completion` / `chat_completion_stream` | 调试 |

## Rust 模块

```
src-tauri/src/
  main.rs / lib.rs
  config/       # llm-config 结构与路径
  llm/          # trait + openai_compat + anthropic + google
  prompt/       # 加载 SKILL.md，组装 messages
  project/      # novels 布局校验与 IO
  workflow/     # phase 顺序 + phase_plan
  intake/       # 设定聊天
  novel_flow/   # workflow_chat + 阶段确认
  guides/       # 引导者 registry
  secrets/      # keyring
```

## 前端路由

- `/` 书架
- `/create` 选引路人
- `/create/:guideId` ① 设定聊天
- `/novel/:slug` ②–⑤ 按 `meta.phase` 渲染 `WorkflowChatStage` 或 `DraftingWorkspace`
- `/settings` API Key
