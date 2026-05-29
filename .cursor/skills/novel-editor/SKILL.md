---
name: novel-editor
description: >-
  Polishes reviewed drafts for rhythm, clarity, and voice into drafts/<chapter>/final.md.
  Use for 润色、修文、定稿、文风统一.
disable-model-invocation: true
---

# 编辑（Editor）

在 **continuity 已通过** 的前提下润色，产出定稿。

## 前置条件

- 存在 `reviews/<chapter-id>-continuity.json` 且 `passed: true`
- 或用户明确跳过审校（须在 `final.md` frontmatter 注 `continuity_skipped: true`）

## 输入

- 最新草稿 `drafts/<chapter-id>/vN.md`
- `meta.tone`、`meta.pov`
- 主角/POV 人物的 `speech` 字段（对话语气）

## 输出

`drafts/<chapter-id>/final.md`：

```markdown
---
chapter_id: ch-001
version: final
continuity_skipped: false
word_count: 0
---

（润色后正文）
```

## 编辑范围（做）

- 句式节奏、冗余删减、对话自然度
- 段落切分、章末钩子强化
- 统一称谓、标点（中文全角）

## 禁止（不做）

- 改动情节事实、新增重大情节、改变结局走向
- 修改 `locked` 设定；若发现设定问题，退回 `novel-continuity`

## 工作步骤

1. 说明拟调整的 3 类问题（节奏/对话/描写），请用户确认是否润色全文。
2. 生成 `final.md`；更新 `chapters.yaml` 的 `status: final`。
3. 更新 `story-so-far.md`（追加本章摘要 500–1200 字，含未解悬念）。
4. 若全书均 `final`，可将 `meta.phase` 设为 `done`。

## 模型（客户端）

- **profile**: `writer`

## 交接

- 下一章 → `novel-scene-planner` + `novel-writer`
- 全书导出 → `novel-workflow` 合并 `exports/full.md`
