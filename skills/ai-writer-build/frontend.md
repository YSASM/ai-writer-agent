# React 前端结构

```
src/
  main.tsx              # Router + StrictMode
  App.tsx               # 布局、导航、health
  styles.css
  lib/
    api.ts              # Tauri invoke 封装
    types.ts
  hooks/
    useChatStream.ts    # 监听 chat-stream 事件
  components/
    CreateNovelForm.tsx
    ChatPanel.tsx       # 角色选择、流式聊天、写草稿
  pages/
    HomePage.tsx        # 列表 + 新建
    NovelPage.tsx       # /novel/:slug 工作台
    SettingsPage.tsx    # Key + llm-config
```

## 路由

| 路径 | 页面 |
|------|------|
| `/` | 项目列表 |
| `/novel/:slug` | 写作工作台 |
| `/settings` | 模型与密钥 |

## 事件

- `chat-stream`：`{ chunk, done }`，由 `run_role_step` / `chat_completion_stream` 发出

## 开发

```powershell
. .\scripts\env\activate-dev.ps1
npm run dev          # 仅 Vite（无 Tauri）
npm run tauri:dev    # 完整桌面应用
```
