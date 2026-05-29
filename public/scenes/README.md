# 场景背景图

应用内「场景背景」默认用 CSS 氛围；若要高清底图，用 Gemini 生成：

```powershell
$env:GEMINI_API_KEY="你的密钥"
npm run scenes:backgrounds
```

输出 `public/scenes/{id}.webp`（酒馆、校园、教堂、废土等）。未生成时界面仍可用渐变背景。
