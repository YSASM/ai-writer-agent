# 小说项目目录约定

所有角色 skill 写入稿件时使用此布局。项目根目录下的 `novels/<slug>/`：

```
novels/<slug>/
  meta.yaml                 # 书名、题材、人称、风格、目标字数/章数
  bible/
    world.md                # 世界观（可标 locked 字段）
    characters/
      <id>.md               # 人物卡（frontmatter + 正文）
    glossary.md             # 专有名词
  outline/
    acts.md                 # 卷/幕说明
    chapters.yaml           # 章表：id, title, pov, premise, status
  scenes/
    <chapter-id>/
      <scene-id>.yaml       # 场景卡
  drafts/
    <chapter-id>/
      v1.md, v2.md, final.md
  reviews/
    <chapter-id>-continuity.json
  story-so-far.md           # 滚动剧情摘要（每章定稿后更新）
  exports/
    full.md
```

## meta.yaml 最小字段

```yaml
title: ""
slug: ""
genre: ""
pov: "第三人称有限"   # 或第一人称等
tone: ""
target_chapters: 30
words_per_chapter: 3000
language: zh-CN
phase: ideation          # ideation | bible | outline | scenes | drafting | review | done
```

## chapters.yaml 条目示例

```yaml
chapters:
  - id: ch-001
    title: ""
    pov: ""
    premise: ""          # 一句话梗概
    status: planned      # planned | outlined | drafted | reviewed | final
```

## 场景卡 scene yaml 示例

```yaml
id: sc-001
chapter_id: ch-001
goal: ""                 # 本场要达成什么
conflict: ""
outcome: ""
characters: []
location: ""
time: ""
notes: ""
```

## 边聊边写原则

1. 先读 `meta.yaml` 的 `phase`，只推进当前阶段或用户明确要求的阶段。
2. 落盘前用简短摘要请用户确认；勿覆盖 `locked: true` 的 bible 内容，除非用户明确要求改设定。
3. 每完成一章定稿，更新 `story-so-far.md`（500–1200 字）。
