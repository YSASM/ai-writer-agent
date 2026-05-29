# 引导者立绘

- 路径：`/guides/<guide_id>.png`（优先）或 `.svg`（占位回退）
- 尺寸：**360×480**（3:4，与 SVG `viewBox` 一致）

## 用 Gemini 批量生成 PNG

1. 在 [Google AI Studio](https://aistudio.google.com/apikey) 创建 API Key
2. 复制 `.env.example` 为 `.env`，填入 `GEMINI_API_KEY=...`（勿提交 git）
3. 安装依赖并运行：

```powershell
npm install
npm run guides:portraits
```

单张 / 强制覆盖：

```powershell
node scripts/generate-guide-portraits.mjs --id neko-mama
node scripts/generate-guide-portraits.mjs --force
```

- 模型：配置可写 `gemini-3-pro-image`，脚本解析为官方 ID `gemini-3-pro-image-preview`（[文档](https://ai.google.dev/gemini-api/docs/image-generation?hl=zh-cn)）
- `imageSize` 默认 `1K`（3:4 约 896×1200，再缩放到 360×480）
- 提示词与画风：`scripts/guide-portraits.config.json`（`styleReference` 为全局画风，如无职转生西幻日漫）
- 重新生成 SVG 占位：`node scripts/generate-guide-svgs.mjs`
