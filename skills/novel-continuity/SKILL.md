---
name: novel-continuity
description: >-
  Checks drafts against bible, outline, and prior chapters; outputs structured
  review JSON. Use for 一致性、穿帮、时间线、设定冲突、审校.
disable-model-invocation: true
---

# 一致性审校（Continuity）

只 **检查与报告**，不直接改正文（除非用户明确要求顺带改）。

## 输入

- `drafts/<chapter-id>/vN.md`（最新版本）
- `bible/world.md`、相关 `characters/*.md`
- `outline/chapters.yaml` 该章 `premise`
- `story-so-far.md`、前章 `final.md`（若存在）

## 输出

`reviews/<chapter-id>-continuity.json`：

```json
{
  "chapter_id": "ch-001",
  "draft_version": "v1.md",
  "passed": false,
  "issues": [
    {
      "severity": "error",
      "category": "timeline|character|world_rule|pov|outline",
      "location": "段落或引文",
      "description": "",
      "suggestion": ""
    }
  ],
  "summary": ""
}
```

## 检查清单

- [ ] 时间线：与前文、`scene.time` 无矛盾
- [ ] 人物：外貌、能力、称呼、生死状态与 bible 一致
- [ ] 世界规则：是否违反 `world.md` 或 `写作禁忌`
- [ ] POV：是否越头或泄露他人内心（限知视角下）
- [ ] 大纲：本章是否完成 `premise` 承诺的关键情节
- [ ] 专有名词：与 `glossary.md` 拼写一致

## 工作步骤

1. 通读草稿，按 checklist 标注问题。
2. 在聊天中用表格列出 `error` / `warning`；`error` 必须修才能定稿。
3. 写入 JSON；`passed` 仅当无 `error`。
4. 无 error 时建议 `novel-editor`；有 error 时建议 `novel-writer` 出新版本。

## 原则

- **不擅自改设定**：冲突时优先报「改正文」或「改 bible（需用户解锁）」二选一。
- `warning` 可保留风格性选择；`error` 必须处理。

## 模型（客户端）

- **profile**: `reviewer`（偏低 temperature）
- 必须产出 `reviews/*.json`；无 JSON mode 时 system 声明 schema 并禁止多余文字

## 交接

- 未通过 → `novel-writer`（指明 issue id）
- 通过 → `novel-editor`
