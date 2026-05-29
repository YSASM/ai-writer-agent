/**
 * 用 Gemini 生成 App 图标源图 → src-tauri/icons/app-icon-source.png（1024×1024）
 *
 *   $env:GEMINI_API_KEY="..."
 *   node scripts/generate-app-icon.mjs [--force]
 *
 * 生成后再执行：npm exec tauri icon src-tauri/icons/app-icon-source.png
 * 以产出 Tauri 所需的多尺寸图标集。
 */

import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import sharp from "sharp";

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const ROOT = path.join(__dirname, "..");
const OUT_DIR = path.join(ROOT, "src-tauri", "icons");
const OUT_PATH = path.join(OUT_DIR, "app-icon-source.png");
const API_BASE = "https://generativelanguage.googleapis.com/v1beta/models";

const PROMPT = [
  "A modern app icon for a creative novel-writing desktop app called a 'word tavern'.",
  "Centered emblem combining a glowing warm amber lantern and a quill pen over an open book,",
  "subtle beer-mug hint, cozy mysterious mood.",
  "Flat vector illustration with soft gradients, warm gold and amber accents, gentle inner glow,",
  "clean silhouette, high contrast, crisp edges.",
  "IMPORTANT: full-bleed square composition — a deep night-blue to charcoal background fills the ENTIRE square canvas edge to edge,",
  "absolutely no white margins, no border, no rounded-corner frame, no padding.",
  "No text, no letters, no watermark. Square 1:1, app icon style.",
].join(" ");

const MODEL_IDS = {
  pro: "gemini-3-pro-image-preview",
  flash31: "gemini-3.1-flash-image-preview",
  flash25: "gemini-2.5-flash-image",
};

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

function resolveModelId(model) {
  const aliases = {
    "gemini-3-pro-image": MODEL_IDS.pro,
    "gemini-3-pro-image-preview": MODEL_IDS.pro,
    "gemini-3.1-flash-image": MODEL_IDS.flash31,
    "gemini-3.1-flash-image-preview": MODEL_IDS.flash31,
  };
  return aliases[model.trim()] ?? model.trim();
}

function buildBody(prompt) {
  return {
    contents: [{ parts: [{ text: prompt }] }],
    generationConfig: {
      responseModalities: ["TEXT", "IMAGE"],
      imageConfig: { aspectRatio: "1:1" },
    },
  };
}

function extractImageBytes(json) {
  for (const c of json.candidates ?? []) {
    for (const part of c.content?.parts ?? []) {
      const inline = part.inlineData ?? part.inline_data;
      if (inline?.data) return Buffer.from(inline.data, "base64");
    }
  }
  throw new Error("响应中无图片数据");
}

async function callGenerate(apiKey, model, body) {
  const url = `${API_BASE}/${resolveModelId(model)}:generateContent`;
  const res = await fetch(url, {
    method: "POST",
    headers: { "Content-Type": "application/json", "x-goog-api-key": apiKey },
    body: JSON.stringify(body),
  });
  return { res, json: await res.json() };
}

async function main() {
  loadDotEnv();
  const force = process.argv.includes("--force");
  const apiKey = process.env.GEMINI_API_KEY?.trim();
  if (!apiKey) {
    console.error("缺少 GEMINI_API_KEY（环境变量或 .env）");
    process.exit(1);
  }
  if (fs.existsSync(OUT_PATH) && !force) {
    console.log(`已存在 ${OUT_PATH}（--force 覆盖）`);
    return;
  }

  const primary = process.env.GEMINI_IMAGE_MODEL?.trim() || "gemini-3-pro-image";
  const models = [primary, "gemini-2.5-flash-image", "gemini-3.1-flash-image-preview"]
    .map(resolveModelId)
    .filter((m, i, arr) => m && arr.indexOf(m) === i);

  fs.mkdirSync(OUT_DIR, { recursive: true });
  let lastErr = "";
  for (const m of models) {
    console.log(`尝试模型 ${m} …`);
    const { res, json } = await callGenerate(apiKey, m, buildBody(PROMPT));
    if (!res.ok) {
      lastErr = `${m}: ${json.error?.message ?? res.status}`;
      console.warn(`  ✗ ${lastErr}`);
      continue;
    }
    try {
      const buffer = extractImageBytes(json);
      await sharp(buffer)
        .resize(1024, 1024, { fit: "cover" })
        .png()
        .toFile(OUT_PATH);
      console.log(`  ✓ 已生成 ${OUT_PATH}`);
      console.log("\n下一步：npm exec tauri icon src-tauri/icons/app-icon-source.png");
      return;
    } catch (e) {
      lastErr = e.message ?? String(e);
      console.warn(`  ✗ ${lastErr}`);
    }
  }
  console.error(`生成失败：${lastErr}`);
  process.exit(1);
}

main().catch((e) => {
  console.error(e);
  process.exit(1);
});
