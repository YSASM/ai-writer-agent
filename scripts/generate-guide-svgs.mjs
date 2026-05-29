import { mkdirSync, writeFileSync } from "node:fs";
import { join, dirname } from "node:path";
import { fileURLToPath } from "node:url";

const __dirname = dirname(fileURLToPath(import.meta.url));
const outDir = join(__dirname, "..", "public", "guides");

const guides = [
  { id: "neko-mama", accent: "#c9a227" },
  { id: "kitsune-barkeep", accent: "#b85c38" },
  { id: "usagi-scribe", accent: "#e8a0b4" },
  { id: "okami-ranger", accent: "#6b7d8a" },
  { id: "fukurou-sleuth", accent: "#4a3f6b" },
  { id: "ryu-host", accent: "#3d8a7a" },
  { id: "tanuki-raconteur", accent: "#8b6914" },
  { id: "komori-curator", accent: "#2d2640" },
  { id: "shika-maiden", accent: "#c4785a" },
  { id: "tori-navigator", accent: "#5b8fd4" },
  { id: "panda-patissier", accent: "#7a9e6a" },
  { id: "ferret-idol", accent: "#9b7ed9" },
  { id: "tako-oracle", accent: "#4a6fa5" },
];

mkdirSync(outDir, { recursive: true });

for (const g of guides) {
  const svg = `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 360 480" role="img" aria-label="${g.id}">
  <defs>
    <linearGradient id="bg" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0%" stop-color="#2a1f14"/>
      <stop offset="100%" stop-color="#1a120c"/>
    </linearGradient>
    <radialGradient id="glow" cx="50%" cy="35%" r="50%">
      <stop offset="0%" stop-color="${g.accent}" stop-opacity="0.35"/>
      <stop offset="100%" stop-color="${g.accent}" stop-opacity="0"/>
    </radialGradient>
  </defs>
  <rect width="360" height="480" fill="url(#bg)"/>
  <rect width="360" height="480" fill="url(#glow)"/>
  <ellipse cx="180" cy="420" rx="110" ry="22" fill="#000" opacity="0.3"/>
  <circle cx="180" cy="195" r="88" fill="#ffe8d6"/>
  <ellipse cx="180" cy="225" rx="62" ry="72" fill="#fff5eb"/>
  <circle cx="135" cy="152" r="26" fill="#ffe8d6"/>
  <circle cx="225" cy="152" r="26" fill="#ffe8d6"/>
  <ellipse cx="158" cy="182" rx="16" ry="20" fill="#2d2018"/>
  <ellipse cx="202" cy="182" rx="16" ry="20" fill="#2d2018"/>
  <circle cx="163" cy="177" r="5" fill="#fff"/>
  <circle cx="207" cy="177" r="5" fill="#fff"/>
  <path d="M168 208 Q180 220 192 208" stroke="#c4785a" stroke-width="2.5" fill="none" stroke-linecap="round"/>
  <path d="M108 108 Q135 72 165 98" fill="${g.accent}" opacity="0.95"/>
  <path d="M252 108 Q225 72 195 98" fill="${g.accent}" opacity="0.95"/>
  <rect x="118" y="268" width="124" height="140" rx="28" fill="${g.accent}" opacity="0.25"/>
  <text x="180" y="455" text-anchor="middle" fill="#d4a574" font-size="13" font-family="system-ui,sans-serif">立绘占位</text>
</svg>`;
  writeFileSync(join(outDir, `${g.id}.svg`), svg, "utf8");
}

console.log(`Wrote ${guides.length} SVGs to ${outDir}`);
