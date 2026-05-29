/**
 * 用 Gemini 生成场景背景图 → public/scenes/{id}.webp
 *
 *   $env:GEMINI_API_KEY="..."
 *   npm run scenes:backgrounds
 *   node scripts/generate-scene-backgrounds.mjs --id campus --force
 */

import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import sharp from "sharp";

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const ROOT = path.join(__dirname, "..");
const OUT_DIR = path.join(ROOT, "public", "scenes");
const CONFIG_PATH = path.join(__dirname, "scene-backgrounds.config.json");
const API_BASE = "https://generativelanguage.googleapis.com/v1beta/models";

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
  const opts = { ids: [], force: false };
  for (let i = 0; i < argv.length; i++) {
    const a = argv[i];
    if (a === "--force") opts.force = true;
    else if (a === "--id" && argv[i + 1]) opts.ids.push(argv[++i]);
    else if (a.startsWith("--id=")) opts.ids.push(a.slice(5));
  }
  return opts;
}

function sleep(ms) {
  return new Promise((r) => setTimeout(r, ms));
}

const MODEL_IDS = {
  pro: "gemini-3-pro-image-preview",
  flash31: "gemini-3.1-flash-image-preview",
  flash25: "gemini-2.5-flash-image",
};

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

function extractImageBytes(responseJson) {
  const candidates = responseJson.candidates ?? [];
  for (const c of candidates) {
    for (const part of c.content?.parts ?? []) {
      const inline = part.inlineData ?? part.inline_data;
      if (inline?.data) {
        return Buffer.from(inline.data, "base64");
      }
    }
  }
  throw new Error("响应中无图片数据");
}

async function callGenerate(apiKey, model, body) {
  const url = `${API_BASE}/${resolveModelId(model)}:generateContent`;
  const res = await fetch(url, {
    method: "POST",
    headers: {
      "Content-Type": "application/json",
      "x-goog-api-key": apiKey,
    },
    body: JSON.stringify(body),
  });
  return { res, json: await res.json() };
}

async function generateWithGemini(apiKey, model, fallbackModel, aspectRatio, imageSize, prompt) {
  const models = [model, fallbackModel]
    .map(resolveModelId)
    .filter((m, i, arr) => m && arr.indexOf(m) === i);
  let lastErr = "";
  for (const m of models) {
    for (const body of bodiesForModel(prompt, aspectRatio, imageSize, m)) {
      const { res, json } = await callGenerate(apiKey, m, body);
      if (!res.ok) {
        lastErr = `${m}: ${json.error?.message ?? res.status}`;
        continue;
      }
      try {
        return extractImageBytes(json);
      } catch (e) {
        lastErr = e.message ?? String(e);
      }
    }
  }
  throw new Error(`生成失败: ${lastErr}`);
}

async function main() {
  loadDotEnv();
  const opts = parseArgs(process.argv.slice(2));
  const apiKey = process.env.GEMINI_API_KEY?.trim();
  if (!apiKey) {
    console.error("缺少 GEMINI_API_KEY（环境变量或 .env）");
    process.exit(1);
  }

  const config = JSON.parse(fs.readFileSync(CONFIG_PATH, "utf8"));
  const model = process.env.GEMINI_IMAGE_MODEL?.trim() || config.model;
  const fallbackModel =
    process.env.GEMINI_IMAGE_MODEL_FALLBACK?.trim() || config.fallbackModel || "";
  const aspectRatio = config.aspectRatio ?? "16:9";
  const width = config.width ?? 1280;
  const height = config.height ?? 720;
  const delayMs = config.delayMs ?? 3500;
  const styleReference = config.styleReference ?? "";

  let scenes = config.scenes ?? [];
  if (opts.ids.length) {
    scenes = scenes.filter((s) => opts.ids.includes(s.id));
  }

  fs.mkdirSync(OUT_DIR, { recursive: true });
  console.log(`输出 ${OUT_DIR} (${width}×${height})\n`);

  for (let i = 0; i < scenes.length; i++) {
    const s = scenes[i];
    const outPath = path.join(OUT_DIR, `${s.id}.webp`);
    if (fs.existsSync(outPath) && !opts.force) {
      console.log(`[skip] ${s.id}`);
      continue;
    }
    const prompt = [s.prompt, styleReference, "Wide cinematic background only."].join(" ");
    console.log(`[${i + 1}/${scenes.length}] ${s.id} …`);
    try {
      const buffer = await generateWithGemini(
        apiKey,
        model,
        fallbackModel,
        aspectRatio,
        "",
        prompt,
      );
      await sharp(buffer)
        .resize(width, height, { fit: "cover" })
        .webp({ quality: 82 })
        .toFile(outPath);
      console.log(`  ✓ ${outPath}`);
    } catch (err) {
      console.error(`  ✗`, err.message ?? err);
    }
    if (i < scenes.length - 1 && delayMs > 0) await sleep(delayMs);
  }
}

main().catch((e) => {
  console.error(e);
  process.exit(1);
});
