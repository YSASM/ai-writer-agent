/**
 * 使用 Google Gemini 官方图像模型批量生成引导者立绘。
 *
 * 输出尺寸与 public/guides/*.svg 占位一致：360×480（3:4）。
 *
 * 用法：
 *   set GEMINI_API_KEY=你的密钥          (Windows cmd)
 *   $env:GEMINI_API_KEY="你的密钥"       (PowerShell)
 *   node scripts/generate-guide-portraits.mjs
 *   node scripts/generate-guide-portraits.mjs --id neko-mama
 *   node scripts/generate-guide-portraits.mjs --force
 *
 * 或在项目根目录 .env 中设置 GEMINI_API_KEY=...
 */

import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import sharp from "sharp";

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const ROOT = path.join(__dirname, "..");
const OUT_DIR = path.join(ROOT, "public", "guides");
const CONFIG_PATH = path.join(__dirname, "guide-portraits.config.json");

const API_BASE =
  "https://generativelanguage.googleapis.com/v1beta/models";

function loadDotEnv() {
  const envPath = path.join(ROOT, ".env");
  if (!fs.existsSync(envPath)) return;
  for (const line of fs.readFileSync(envPath, "utf8").split(/\r?\n/)) {
    const trimmed = line.trim();
    if (!trimmed || trimmed.startsWith("#")) continue;
    const eq = trimmed.indexOf("=");
    if (eq <= 0) continue;
    const key = trimmed.slice(0, eq).trim();
    let val = trimmed.slice(eq + 1).trim();
    if (
      (val.startsWith('"') && val.endsWith('"')) ||
      (val.startsWith("'") && val.endsWith("'"))
    ) {
      val = val.slice(1, -1);
    }
    if (!(key in process.env)) process.env[key] = val;
  }
}

function parseArgs(argv) {
  const opts = { ids: [], force: false, dryRun: false };
  for (let i = 0; i < argv.length; i++) {
    const a = argv[i];
    if (a === "--force") opts.force = true;
    else if (a === "--dry-run") opts.dryRun = true;
    else if (a === "--id" && argv[i + 1]) opts.ids.push(argv[++i]);
    else if (a.startsWith("--id=")) opts.ids.push(a.slice(5));
  }
  return opts;
}

function sleep(ms) {
  return new Promise((r) => setTimeout(r, ms));
}

function buildPrompt(base, styleReference) {
  return [
    base,
    styleReference,
    "Japanese anime animal-girl, young cute girl, visible animal ears and tail.",
    "Half-body portrait for visual novel character select UI.",
    "Setting: cozy fantasy writing tavern interior in a western fantasy world.",
    "Wholesome, not sexualized, no text, no watermark, no logo.",
  ]
    .filter(Boolean)
    .join(" ");
}

function extractImageBytes(responseJson) {
  const candidates = responseJson.candidates ?? [];
  for (const c of candidates) {
    const parts = c.content?.parts ?? [];
    for (const part of parts) {
      const inline = part.inlineData ?? part.inline_data;
      if (inline?.data) {
        return {
          buffer: Buffer.from(inline.data, "base64"),
          mime: inline.mimeType ?? inline.mime_type ?? "image/png",
        };
      }
    }
  }
  const textParts = candidates
    .flatMap((c) => c.content?.parts ?? [])
    .map((p) => p.text)
    .filter(Boolean);
  throw new Error(
    `响应中无图片数据。${textParts.length ? `模型文本: ${textParts.join(" ").slice(0, 200)}` : JSON.stringify(responseJson).slice(0, 400)}`,
  );
}

/**
 * 官方模型 ID（Nano Banana）
 * @see https://ai.google.dev/gemini-api/docs/image-generation?hl=zh-cn
 */
const MODEL_IDS = {
  pro: "gemini-3-pro-image-preview",
  flash31: "gemini-3.1-flash-image-preview",
  flash25: "gemini-2.5-flash-image",
};

/** 用户简写 → 官方 ID */
function resolveModelId(model) {
  const m = model.trim();
  const aliases = {
    "gemini-3-pro-image": MODEL_IDS.pro,
    "gemini-3-pro-image-preview": MODEL_IDS.pro,
    "gemini-3.1-flash-image": MODEL_IDS.flash31,
    "gemini-3.1-flash-image-preview": MODEL_IDS.flash31,
  };
  return aliases[m] ?? m;
}

function isGemini3ProImage(model) {
  return resolveModelId(model) === MODEL_IDS.pro;
}

function isGemini31Image(model) {
  return resolveModelId(model) === MODEL_IDS.flash31;
}

function isGemini25Image(model) {
  return resolveModelId(model) === MODEL_IDS.flash25;
}

function isGemini3Image(model) {
  return isGemini3ProImage(model) || isGemini31Image(model);
}

/**
 * Gemini 3 Pro / 3.1 Flash Image：官方 REST 用 generationConfig.imageConfig
 * （与 Go SDK ImageConfig 一致；见文档「宽高比和图片大小」）
 */
function buildGemini3Bodies(prompt, aspectRatio, imageSize) {
  const imageConfig = { aspectRatio };
  if (imageSize) imageConfig.imageSize = imageSize;
  return [
    {
      contents: [{ parts: [{ text: prompt }] }],
      generationConfig: {
        responseModalities: ["TEXT", "IMAGE"],
        imageConfig,
      },
    },
  ];
}

function buildGemini25Body(prompt, aspectRatio) {
  return {
    contents: [{ parts: [{ text: prompt }] }],
    generationConfig: {
      responseModalities: ["TEXT", "IMAGE"],
      imageConfig: { aspectRatio },
    },
  };
}

function bodiesForModel(prompt, aspectRatio, imageSize, model) {
  const id = resolveModelId(model);
  if (isGemini3Image(id)) return buildGemini3Bodies(prompt, aspectRatio, imageSize);
  if (isGemini25Image(id)) return [buildGemini25Body(prompt, aspectRatio)];
  return buildGemini3Bodies(prompt, aspectRatio, imageSize);
}

async function callGenerate(apiKey, model, body) {
  const url = `${API_BASE}/${model}:generateContent`;
  const res = await fetch(url, {
    method: "POST",
    headers: {
      "Content-Type": "application/json",
      "x-goog-api-key": apiKey,
    },
    body: JSON.stringify(body),
  });
  const json = await res.json();
  return { res, json };
}

async function generateWithGemini(
  apiKey,
  model,
  fallbackModel,
  aspectRatio,
  imageSize,
  prompt,
) {
  const models = [model, fallbackModel]
    .map(resolveModelId)
    .filter((m, i, arr) => m && arr.indexOf(m) === i);
  let lastErr = "";

  for (const m of models) {
    const bodies = bodiesForModel(prompt, aspectRatio, imageSize, m);
    for (const body of bodies) {
      const { res, json } = await callGenerate(apiKey, m, body);
      if (!res.ok) {
        lastErr = `${m}: ${json.error?.message ?? res.status}`;
        continue;
      }
      try {
        return { ...extractImageBytes(json), modelUsed: m };
      } catch (e) {
        lastErr = e.message ?? String(e);
      }
    }
  }

  throw new Error(`生成失败: ${lastErr}`);
}

async function savePortrait(buffer, mime, outPath, width, height) {
  let pipeline = sharp(buffer);
  const meta = await pipeline.metadata();
  if (!meta.width || !meta.height) {
    throw new Error("无法读取生成图片尺寸");
  }
  await pipeline
    .resize(width, height, { fit: "cover", position: "top" })
    .png({ compressionLevel: 9 })
    .toFile(outPath);
  return { from: `${meta.width}x${meta.height}`, to: `${width}x${height}`, mime };
}

async function main() {
  loadDotEnv();
  const opts = parseArgs(process.argv.slice(2));
  const apiKey = process.env.GEMINI_API_KEY?.trim();
  if (!apiKey) {
    console.error(
      "缺少 GEMINI_API_KEY。请在环境变量或项目根 .env 中设置（勿提交到 git）。",
    );
    process.exit(1);
  }

  const config = JSON.parse(fs.readFileSync(CONFIG_PATH, "utf8"));
  const model = process.env.GEMINI_IMAGE_MODEL?.trim() || config.model;
  const fallbackModel =
    process.env.GEMINI_IMAGE_MODEL_FALLBACK?.trim() ||
    config.modelFallback ||
    "";
  const imageSize =
    process.env.GEMINI_IMAGE_SIZE?.trim() || config.imageSize || "";
  const width = config.width ?? 360;
  const height = config.height ?? 480;
  const aspectRatio = config.aspectRatio ?? "3:4";
  const delayMs = config.delayMs ?? 4000;
  const styleReference = config.styleReference ?? "";

  let guides = config.guides ?? [];
  if (opts.ids.length) {
    guides = guides.filter((g) => opts.ids.includes(g.id));
    const missing = opts.ids.filter((id) => !guides.some((g) => g.id === id));
    if (missing.length) {
      console.error("未知 guide id:", missing.join(", "));
      process.exit(1);
    }
  }

  fs.mkdirSync(OUT_DIR, { recursive: true });
  console.log(`模型: ${model}${fallbackModel ? ` (回退: ${fallbackModel})` : ""}`);
  if (imageSize) console.log(`生成分辨率档位: ${imageSize}`);
  console.log(`输出: ${OUT_DIR} (${width}×${height}, aspect ${aspectRatio})`);
  console.log(`共 ${guides.length} 张\n`);

  let ok = 0;
  let skip = 0;
  let fail = 0;

  for (let i = 0; i < guides.length; i++) {
    const g = guides[i];
    const outPath = path.join(OUT_DIR, `${g.id}.png`);
    if (fs.existsSync(outPath) && !opts.force) {
      console.log(`[skip] ${g.id} — 已存在，使用 --force 覆盖`);
      skip++;
      continue;
    }

    const prompt = buildPrompt(g.prompt, styleReference);
    console.log(`[${i + 1}/${guides.length}] ${g.id} …`);

    if (opts.dryRun) {
      console.log(`  prompt: ${prompt.slice(0, 120)}…`);
      continue;
    }

    try {
      const { buffer, mime, modelUsed } = await generateWithGemini(
        apiKey,
        model,
        fallbackModel,
        aspectRatio,
        imageSize,
        prompt,
      );
      const info = await savePortrait(buffer, mime, outPath, width, height);
      console.log(
        `  ✓ ${outPath} (${info.from} → ${info.to}${modelUsed !== model ? `, ${modelUsed}` : ""})`,
      );
      ok++;
    } catch (err) {
      console.error(`  ✗ ${g.id}:`, err.message ?? err);
      fail++;
    }

    if (i < guides.length - 1 && delayMs > 0) {
      await sleep(delayMs);
    }
  }

  console.log(`\n完成: 成功 ${ok}, 跳过 ${skip}, 失败 ${fail}`);
  if (fail > 0) process.exit(1);
}

main().catch((e) => {
  console.error(e);
  process.exit(1);
});
