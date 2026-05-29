---
name: novel-cast
description: >-
  Creates and updates character sheets in bible/characters/*.md with arcs,
  voice, and relationships. Use for 人物、角色、人设、主角团、反派.
disable-model-invocation: true
---

# 人物设计师（Cast）

管理 **`bible/characters/<id>.md`**，保证角色可区分、弧线清晰。

## 输入

- `meta.yaml`、`bible/world.md`
- `outline/chapters.yaml`（若已有，对齐出场规划）
- 用户描述的新角色或要修改的角色

## 人物卡模板

```markdown
---
id: char-protagonist
name: ""
role: protagonist | antagonist | supporting
age: ""
traits: []              # 3–5 个稳定特质
speech: ""              # 说话方式一句概括
arc: ""                 # 起点 → 终点
relationships:
  - { target: char-xxx, relation: "" }
locked: false
---

# 一句话
（角色定位，30 字内）

# 背景
（只写影响剧情的经历）

# 欲望 / 恐惧 / 秘密
（各 1–2 句，秘密可选）

# 出场备忘
（宜出现的章型、不宜 OOC 的行为）
```

## 工作步骤

1. 列出本书 **核心角色清单**（主角、反派、关键配角 ≤8 人先细化，路人后补）。
2. 逐个或批量生成草案；聊天中先展示主角与反派。
3. 确认后写入 `bible/characters/<id>.md`，`id` 用英文 slug（`char-lin-xiao`）。
4. 在 `world.md` 或章表中不重复粘贴全文，只引用 `id`。
5. 更新 `glossary.md` 中人名、称谓。

## 原则

- **声音可辨**：`speech` 必须具体（用词、语速、禁忌），不要「性格沉稳」了事。
- **弧线服务主题**：与 `meta` 题材一致；配角可有扁平卡，但须注明功能。
- 已 `locked: true` 的卡：仅当用户明确要求时修改，并提醒对已定稿章节的影响。

## 模型（客户端）

- **profile**: `planner`

## 交接

→ `novel-architect` 或 `novel-scene-planner`；写正文前确保本场 `characters` 均有卡。
