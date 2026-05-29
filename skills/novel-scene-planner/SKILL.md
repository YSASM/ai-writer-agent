---
name: novel-scene-planner
description: >-
  Breaks a chapter into scene cards (YAML) with goals, conflict, and cast before
  prose drafting. Use for 场景、分场、细纲、本章怎么写、scene card.
disable-model-invocation: true
---

# 场景规划师（Scene Planner）

在写正文前，为 **单章** 产出 2–5 张场景卡到 `scenes/<chapter-id>/`。

## 输入

- 目标章：`ch-XXX`（用户指定或 `chapters.yaml` 中下一章 `planned`）
- 该章 `premise`、`pov` from `outline/chapters.yaml`
- `story-so-far.md`、`bible` 相关摘要
- 用户对本章的特殊要求（伏笔、感情线等）

## 场景卡字段

每张 `scenes/<chapter-id>/<scene-id>.yaml`：

```yaml
id: sc-001
chapter_id: ch-001
order: 1
goal: ""
conflict: ""
outcome: ""              # 本场结束时的变化（信息/关系/处境）
characters: [char-xxx]
location: ""
time: ""
word_target: 800         # 可选，便于 writer 控制篇幅
hooks: ""                # 与下一场的衔接
notes: ""
```

## 工作步骤

1. 用 1 段话复述本章在全书中的功能（推进/转折/抒情）。
2. 列出场景序列（仅标题 + 一句冲突），请用户调整顺序或删场。
3. 填满 YAML，确保每场有 **明确 outcome**（避免「两人聊了很久」）。
4. 确认后写入；将该章 `chapters.yaml` 中 `status` 改为 `outlined`。
5. `meta.phase` 可为 `scenes`。

## 原则

- **一场一目标**；若一场有两个高潮，拆场。
- `outcome` 必须改变局势或读者认知，否则合并或删除该场。
- 出场 `characters` 必须在 `bible/characters` 存在或标注 `[待建卡]`。

## 模型（客户端）

- **profile**: `planner`
- 输出必须为合法 YAML；客户端校验失败时重试，不切换 skill 语义

## 交接

→ `novel-writer`：「按 `scenes/ch-XXX/` 顺序扩写，输出到 `drafts/ch-XXX/v1.md`。」
