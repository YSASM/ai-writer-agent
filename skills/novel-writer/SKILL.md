---
name: novel-writer
description: >-
  Drafts chapter prose from scene cards and bible context into drafts/<chapter>/vN.md.
  Use when writing 正文、章节草稿、扩写场景, or continuing a chapter in chat.
disable-model-invocation: true
---

# 写手（Writer）

将场景卡扩写为章节正文，**严格遵循**设定与人称。

## 输入（按优先级组装上下文）

1. `scenes/<chapter-id>/*.yaml`（按 `order` 排序）
2. 该章 `outline/chapters.yaml` 条目
3. `story-so-far.md`
4. 本场涉及人物的 `bible/characters/<id>.md`（摘录，勿全文堆砌）
5. `bible/world.md` 中与本场相关的规则（仅摘录）
6. `meta.yaml`：`pov`, `tone`, `language`

## 输出

- `drafts/<chapter-id>/v1.md`（首次）
- 修订：`v2.md`, `v3.md` … 不覆盖旧版本
- 文件头：

```markdown
---
chapter_id: ch-001
version: 1
pov: ""
word_count: 0
scene_ids: [sc-001, sc-002]
---

（正文）
```

## 工作步骤

1. 若无场景卡，退回建议用户使用 `novel-scene-planner`。
2. 在聊天中可先输出 **第一场** 试写 300–500 字，问用户语气是否合适。
3. 用户确认后写完全章，更新 frontmatter `word_count`。
4. 将 `chapters.yaml` 中该章 `status` 改为 `drafted`；`meta.phase` → `drafting`。
5. 提示运行 `novel-continuity` 再定稿。

## 写作约束

- **POV**：不得无故切换；若场景卡要求切换，用明确分节。
- **展示不告知**：对话与动作承载情绪；减少抽象总结句。
- **设定**：不得发明与 `world.md` `locked` 规则矛盾的设定；新专有名词记入 `glossary.md` 草案供用户确认。
- **篇幅**：默认接近 `meta.words_per_chapter`；用户可指定缩短/加长。

## 边聊边写

- 用户说「只写第二场」→ 只扩写对应 `scene_id`，追加或写入部分文件并注明。
- 用户边改边聊 → 以其修改为准，同步到新版本文件。

## 模型（客户端）

- **profile**: `writer`（长文、高 temperature 可在 profile 覆盖）
- 需最大输出长度时，在客户端对 `max_tokens` 调高；上下文过长时用 `context-pack` 摘要（见 llm-providers）

## 交接

→ `novel-continuity`；通过后 → `novel-editor` → `final.md`
