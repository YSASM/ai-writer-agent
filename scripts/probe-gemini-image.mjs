import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const root = path.join(path.dirname(fileURLToPath(import.meta.url)), "..");
for (const line of fs.readFileSync(path.join(root, ".env"), "utf8").split(/\r?\n/)) {
  const m = line.match(/^GEMINI_API_KEY=(.+)$/);
  if (m) process.env.GEMINI_API_KEY = m[1].trim().replace(/^["']|["']$/g, "");
}

const k = process.env.GEMINI_API_KEY;
const prompt = "cute cat girl anime portrait half body, no text";
const model = "gemini-3-pro-image-preview";

const bodies = [
  ["imageConfig", {
    generationConfig: {
      responseModalities: ["TEXT", "IMAGE"],
      imageConfig: { aspectRatio: "3:4", imageSize: "1K" },
    },
  }],
  ["responseFormat", {
    generationConfig: {
      responseFormat: { image: { aspectRatio: "3:4", imageSize: "1K" } },
    },
  }],
  ["minimal", { generationConfig: {} }],
];

for (const [label, gen] of bodies) {
  const r = await fetch(
    `https://generativelanguage.googleapis.com/v1beta/models/${model}:generateContent`,
    {
      method: "POST",
      headers: { "Content-Type": "application/json", "x-goog-api-key": k },
      body: JSON.stringify({ contents: [{ parts: [{ text: prompt }] }], ...gen }),
    },
  );
  const j = await r.json();
  const img = j.candidates?.[0]?.content?.parts?.find((p) => p.inlineData || p.inline_data);
  console.log(label, r.status, img ? "OK" : (j.error?.message ?? "").slice(0, 100));
}
