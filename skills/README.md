# 小说创作 Skills

边聊边写 / **纯 Tauri 客户端** 共用的多角色 Skills。Cursor 通过 `.cursor/skills` 加载（目录联接至本文件夹）。LLM 由用户 API Key 直连厂商，见 [_shared/llm-providers.md](_shared/llm-providers.md)。

## 角色一览

| Skill | 用途 |
|-------|------|
| `novel-workflow` | 总协调：阶段、目录、何时用哪个角色 |
| `novel-intake` | 建书引导：十问 + 追问 + 收束书名与介绍 |
| `novel-architect` | 卷/幕结构、章表 |
| `novel-worldbuilder` | 世界观 bible |
| `novel-cast` | 人物卡 |
| `novel-scene-planner` | 章内场景卡 |
| `novel-writer` | 正文草稿 |
| `novel-continuity` | 一致性审校 |
| `novel-editor` | 润色定稿 |

## 使用方式

1. 在对话中说清项目 `slug` 或路径 `novels/<slug>/`。
2. 用 `@novel-workflow` 开始或恢复；按提示 `@` 具体角色。
3. 各角色 skill 默认需显式引用（`disable-model-invocation: true`），避免误触发。

## 共享约定

| 文件 | 内容 |
|------|------|
| [_shared/project-layout.md](_shared/project-layout.md) | 小说目录结构 |
| [_shared/llm-providers.md](_shared/llm-providers.md) | 多厂商、无服务端调用约定 |
| [_shared/llm-config.example.yaml](_shared/llm-config.example.yaml) | 角色 → profile → provider |
| [_shared/models/presets.yaml](_shared/models/presets.yaml) | 常用模型 UI 预设 |
