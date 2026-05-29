# AI Writer Agent

**纯客户端** 长篇小说 Agent：多角色 skill + 本地 `novels/<slug>/` 稿件；用户自备 API Key 直连 OpenAI / Anthropic / Gemini / DeepSeek / 通义 / 智谱 / Ollama 等，**无自有服务端**。

**Tauri 2 + React + TypeScript** 桌面壳（可选仍用 Cursor 编辑 `novels/` 稿件）。

## 快速开始

1. 打开本仓库为 Cursor 工作区。
2. 对话中 `@novel-workflow`，说明题材与书名，创建 `novels/<slug>/`。
3. 按工作流依次 `@novel-worldbuilder`、`@novel-cast`、`@novel-architect` … 或在单章写作时 `@novel-scene-planner` → `@novel-writer`。

## 目录

- `skills/` — 各角色 Agent Skill（见 [skills/README.md](skills/README.md)）
- `novels/` — 小说项目数据（创作时生成）

## 模型与密钥

- 约定：[skills/_shared/llm-providers.md](skills/_shared/llm-providers.md)
- 预设：[skills/_shared/models/presets.yaml](skills/_shared/models/presets.yaml)

## 开发环境（Windows）

| 组件 | 位置 / 说明 |
|------|-------------|
| Rust | `D:\env\rust`（`RUSTUP_HOME` / `CARGO_HOME`） |
| MSVC | 已检测到 `D:\ide\Microsoft Visual Studio\18\BuildTools` |
| Node | `D:\env\nvm` + `D:\env\nodejs`（当前建议 **v22**，`nvm use 22.16.0`） |

```powershell
cd d:\workspace\ai-writer-agent
. .\scripts\env\activate-dev.ps1   # Rust + MSVC
.\scripts\env\verify-dev.ps1       # 检查环境
.\scripts\dev.ps1 check            # cargo check（需 MSVC）
.\scripts\dev-cargo.ps1 check      # 在 vcvars64 内编译（推荐若缺 kernel32.lib）
.\scripts\dev.ps1 npm-install      # 需 Node
.\scripts\dev.ps1 tauri-dev        # 启动桌面应用
.\scripts\push.ps1 -Message "chore: update"   # 一键 add/commit/push
.\scripts\dev.ps1 drafting-regression       # 起草链路回归预检+清单
```

详见 [D:\env\README.md](file:///D:/env/README.md) 与 [@ai-writer-build](skills/ai-writer-build/progress.md)。

## 下一步（计划）

见 [skills/ai-writer-build/progress.md](skills/ai-writer-build/progress.md)。
