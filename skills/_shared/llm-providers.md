# 纯客户端 LLM 调用约定（多模型）

应用 **不经过自有服务端**：用户在本机填写 API Key，客户端直连各厂商 API。Skills 只描述「说什么」；**模型与鉴权由客户端配置**，与 skill 角色解耦。

## 设计原则

1. **Provider 适配器**，不把业务逻辑写死在某一品牌。
2. **OpenAI 兼容层优先**：国内多数中转、DeepSeek、Moonshot、智谱部分端点、Ollama/LM Studio、Groq、Together 等可走同一套 `chat/completions`。
3. **原生适配器补全**：Anthropic Messages、Google Gemini GenerateContent、（可选）Azure OpenAI 变体。
4. **按角色选模型**（`planner` / `writer` / `reviewer`），用户可覆盖，skill 不绑定具体型号。
5. **输出可解析**：优先 JSON/YAML；模型不支持 `response_format: json_object` 时，用「仅输出 JSON」+ 客户端校验与重试。

## 配置文件（应用根目录或用户数据目录）

`llm-config.yaml`（勿提交 Git；提供 `llm-config.example.yaml`）：

```yaml
defaults:
  temperature: 0.7
  max_tokens: 8192
  timeout_secs: 120

# 每个 skill 角色映射到 profile；profile 再映射到具体连接
roles:
  novel-architect: planner
  novel-worldbuilder: planner
  novel-cast: planner
  novel-scene-planner: planner
  novel-writer: writer
  novel-continuity: reviewer
  novel-editor: writer

profiles:
  planner:
    provider_id: openai_compat
    model: deepseek-chat
  writer:
    provider_id: openai_compat
    model: deepseek-chat
  reviewer:
    provider_id: openai_compat
    model: deepseek-chat

providers:
  openai_compat:
    kind: openai_compat
    base_url: https://api.deepseek.com/v1
    api_key: ${DEEPSEEK_API_KEY}   # 实际存 keyring，此处仅占位
    extra_headers: {}

  openai:
    kind: openai_compat
    base_url: https://api.openai.com/v1
    api_key: ${OPENAI_API_KEY}

  anthropic:
    kind: anthropic
    base_url: https://api.anthropic.com
    api_key: ${ANTHROPIC_API_KEY}

  google:
    kind: google
    base_url: https://generativelanguage.googleapis.com
    api_key: ${GOOGLE_API_KEY}

  ollama:
    kind: openai_compat
    base_url: http://127.0.0.1:11434/v1
    api_key: ollama
```

**API Key 存储**：仅 OS 密钥链 / 加密本地库，不落盘明文到仓库。

## Provider 类型（客户端实现清单）

| kind | 典型厂商 | 说明 |
|------|----------|------|
| `openai_compat` | OpenAI、DeepSeek、Moonshot、通义兼容模式、零一、MiniMax 兼容、OpenRouter、Groq、Together、SiliconFlow、Ollama、LM Studio | `POST {base_url}/chat/completions` |
| `anthropic` | Claude | Messages API；system 单独字段 |
| `google` | Gemini | `generateContent`；长上下文注意计费 |
| `azure_openai` | Azure | `api-key` 头 + deployment 路径（可选二期） |

新增厂商：若文档标明 OpenAI 兼容，只加 `providers` 条目，**不改 skill**。

## 内置模型预设（`models/presets.yaml`，供 UI 下拉）

用户可选预设，再自行改 `base_url` / `model` id。

| preset_id | 显示名 | kind | 默认 base_url | 示例 model id |
|-----------|--------|------|---------------|---------------|
| openai | OpenAI | openai_compat | https://api.openai.com/v1 | gpt-4o, gpt-4o-mini |
| anthropic | Anthropic | anthropic | https://api.anthropic.com | claude-sonnet-4-20250514, claude-3-5-haiku-20241022 |
| google | Google Gemini | google | generativelanguage.googleapis.com | gemini-2.0-flash, gemini-1.5-pro |
| deepseek | DeepSeek | openai_compat | https://api.deepseek.com/v1 | deepseek-chat, deepseek-reasoner |
| moonshot | Moonshot Kimi | openai_compat | https://api.moonshot.cn/v1 | moonshot-v1-8k, moonshot-v1-32k |
| zhipu | 智谱 | openai_compat | https://open.bigmodel.cn/api/paas/v4 | glm-4-flash, glm-4-plus |
| qwen | 通义千问 | openai_compat | https://dashscope.aliyuncs.com/compatible-mode/v1 | qwen-plus, qwen-max |
| doubao | 豆包（火山） | openai_compat | 用户控制台提供的兼容端点 | 按控制台 |
| yi | 零一万物 | openai_compat | https://api.lingyiwanwu.com/v1 | yi-large |
| minimax | MiniMax | openai_compat | 官方兼容端点 | abab6.5s-chat |
| openrouter | OpenRouter | openai_compat | https://openrouter.ai/api/v1 | 多模型聚合 |
| groq | Groq | openai_compat | https://api.groq.com/openai/v1 | llama-3.3-70b-versatile |
| ollama | Ollama 本地 | openai_compat | http://127.0.0.1:11434/v1 | qwen2.5, llama3.2 |
| lmstudio | LM Studio 本地 | openai_compat | http://127.0.0.1:1234/v1 | 用户本地模型名 |

厂商会更名：**以用户填写的 `model` 字符串为准**，预设仅作快捷入口。

## 按角色推荐能力（非强制）

| profile | 用途 | 建议能力 | max_tokens 参考 |
|---------|------|----------|-----------------|
| planner | 大纲、设定、场景卡 | 中等上下文、可便宜 | 4096–8192 |
| writer | 正文 | 强文学性、长输出 | 8192–16384 |
| reviewer | 审校 JSON | 遵循指令、可便宜 | 4096 |

**上下文截断**（客户端实现，与模型无关）：

1. 全量 `meta` + 相关 bible 摘录 + `story-so-far.md`
2. 当前章场景卡 + 前一章 `final` 摘要（非全文，若超长）
3. 离屏时写 `context-pack.md` 缓存摘要，避免重复 token

## 各 Provider 调用差异（实现时注意）

### openai_compat

- 路径：`/chat/completions`
- 流式：`stream: true`，SSE
- JSON：`response_format: { type: json_object }`（部分模型忽略，需 prompt 兜底）

### anthropic

- 路径：`/v1/messages`
- `system` 独立；多轮用 `messages`
- 无 `response_format` 时：system 加「只输出合法 JSON」

### google

- `systemInstruction` + `contents`
- 安全过滤可能截断创作内容：小说项目可在设置中降低 block（若 API 支持）

### 本地 Ollama / LM Studio

- `api_key` 可填任意非空字符串
- 超时加长；无网环境仅此类可用

## Skill 与模型的关系

- Skill 正文 **不出现** 具体型号（如「必须用 GPT-4」）。
- 每个角色 skill 文末注明 **profile**（planner / writer / reviewer）。
- 客户端执行 skill 时：加载 SKILL.md → 拼 system（skill + 项目上下文）→ 用 `roles[skill_name]` 查 profile → 调对应 provider。

## 失败与重试

| 错误 | 行为 |
|------|------|
| 401 / 403 | 提示检查 Key 与 base_url，不自动重试 |
| 429 | 指数退避 2–3 次 |
| 上下文超长 | 自动缩减 context-pack，重试一次 |
| 非 JSON 输出 | 同一 profile 重试；可选 fallback `reviewer` 模型 |

## Cursor 内手动使用时

用户在 Cursor 自带模型中对话时，仍遵循 skill 写作规范；**无法**读取本应用 `llm-config.yaml`。在纯客户端 App 中才走上述多 Provider 路径。
