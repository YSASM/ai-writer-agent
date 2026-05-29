# 酒馆引导者（文风 Persona Skills）

用户在「文字酒馆」建书前选择一位引导者；应用加载 `guides/<id>/SKILL.md` + `registry.yaml` 注入 intake 对话人格。

## 十二位引导者与文风

| ID | 名字 | 文风 |
|----|------|------|
| neko-mama | 缪娅 | 西幻奇幻 |
| kitsune-barkeep | 小狐 | 古风仙侠 |
| usagi-scribe | 棉棉 | 都市言情 |
| okami-ranger | 灰牙 | 末世废土 |
| fukurou-sleuth | 胡桃 | 悬疑推理 |
| ryu-host | 璃音 | 东方玄幻 |
| tanuki-raconteur | 豆豆 | 无限流 |
| komori-curator | 夜奈 | 克苏鲁恐怖 |
| shika-maiden | 小鹿 | 古言情感 |
| tori-navigator | 啾啾 | 科幻星际 |
| panda-patissier | 团子 | 治愈日常 |
| ferret-idol | 闪闪 | 青春校园 |
| tako-oracle | 墨墨 | 全文风·罗盘（文风未定 / 怪世界观） |

## 立绘

- 注册表字段 `portrait` / `portrait_fallback` 指向 `public/guides/<id>.png` 与 `.svg`
- 替换 PNG 即可升级立绘；`node scripts/generate-guide-svgs.mjs` 可重生 SVG 占位

## 新增引导者

1. 在 `registry.yaml` 增加条目（含 `opening`、立绘路径、`accent`）
2. 新建 `guides/<id>/SKILL.md`（口吻、禁忌、范例句）
3. 放入 `public/guides/<id>.png` 或运行 SVG 脚本
