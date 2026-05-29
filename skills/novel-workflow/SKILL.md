---
name: novel-workflow
description: >-
  Orchestrates novel writing: project layout, phase gates, role skills, and
  client-side LLM profiles (user API keys, no app server). Use for 边聊边写,
  pure desktop client (Tauri), or Cursor; multi-provider models via llm-config.
---

# 小说创作工作流（边聊边写）

**纯客户端**：无自有服务端；LLM 由用户 API Key 直连厂商（见 [_shared/llm-providers.md](../_shared/llm-providers.md)）。本仓库用 **多角色 skill + 本地 `novels/<slug>/` 稿件**；Tauri 应用负责执行 skill 与写盘，Cursor 可并行作辅助编辑器。

用户在对话/UI 中决策，Agent 按角色产出并写入项目目录。

## 开始前

1. 确认或创建项目目录，见 [_shared/project-layout.md](../_shared/project-layout.md)。
2. 读取 `novels/<slug>/meta.yaml` 的 `phase` 与用户最新消息。
3. 只激活**一个**主角色 skill（见下表），除非用户要求串联多步。

## 阶段与角色

| phase | 角色 skill | 主要产出 |
|-------|------------|----------|
| ideation | `novel-intake`（建书聊天）或后续对话 | `meta.yaml`、`intake/` 对话记录 |
| bible | `novel-worldbuilder` → `novel-cast` | `bible/world.md`, `bible/characters/*.md` |
| outline | `novel-architect` | `outline/acts.md`, `outline/chapters.yaml` |
| scenes | `novel-scene-planner` | `scenes/<chapter-id>/*.yaml` |
| drafting | `novel-writer` | `drafts/<chapter-id>/vN.md` |
| review | `novel-continuity` → `novel-editor` | `reviews/*.json`, `drafts/.../final.md` |
| done | — | `exports/full.md` |

顺序可灵活：用户说「先写第三章」则先加载 `novel-scene-planner` 或 `novel-writer`，但须警告缺失的 bible/大纲。

## 对话节奏（默认）

```
理解意图 → 说明本步将产出什么 → 生成草案（聊天中展示）→ 用户确认 → 写入文件 → 提示下一步/可 @ 的角色
```

**禁止**：未经确认覆盖已定稿的 `final.md` 或带 `locked: true` 的设定。

## 新建项目（应用内）

用户点击「开始聊聊你的故事」→ 走 **`novel-intake`**：基础十问 → AI 追问 2–5 条 → 收束确认 → 创建 `novels/<slug>/`。

## 新建项目 checklist

```
- [ ] 完成 novel-intake 或商定 slug，创建 novels/<slug>/ 与 meta.yaml
- [ ] 世界观与人设（worldbuilder, cast）
- [ ] 章表（architect）— 用户确认 chapters.yaml
- [ ] 按章：场景卡 → 草稿 → 审校 → 定稿 → 更新 story-so-far.md
```

## 角色 skill 索引

| Skill | 路径 |
|-------|------|
| 总纲 / 章表 | `skills/novel-architect/SKILL.md` |
| 世界观 | `skills/novel-worldbuilder/SKILL.md` |
| 人物 | `skills/novel-cast/SKILL.md` |
| 场景卡 | `skills/novel-scene-planner/SKILL.md` |
| 正文 | `skills/novel-writer/SKILL.md` |
| 一致性 | `skills/novel-continuity/SKILL.md` |
| 润色 | `skills/novel-editor/SKILL.md` |

客户端执行流水线时：每步读取对应 `skills/novel-*/SKILL.md` + `llm-config` 中该角色的 **profile**（planner / writer / reviewer）。

## 模型配置（客户端）

- 示例：[_shared/llm-config.example.yaml](../_shared/llm-config.example.yaml)
- 预设列表：[_shared/models/presets.yaml](../_shared/models/presets.yaml)
- Key 仅存本机密钥链，请求直连 `providers.*.base_url`

## 导出全书

当用户要求导出：按 `outline/chapters.yaml` 顺序合并各章 `drafts/<id>/final.md`（无 final 则用最新 vN）到 `exports/full.md`。
