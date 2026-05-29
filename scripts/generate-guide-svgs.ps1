# 生成引导者立绘占位 SVG（日系 Q 版轮廓 + 主题色）
$guides = @(
  @{ id = "neko-mama"; accent = "#c9a227"; ears = "cat" },
  @{ id = "kitsune-barkeep"; accent = "#b85c38"; ears = "fox" },
  @{ id = "usagi-scribe"; accent = "#e8a0b4"; ears = "rabbit" },
  @{ id = "okami-ranger"; accent = "#6b7d8a"; ears = "wolf" },
  @{ id = "fukurou-sleuth"; accent = "#4a3f6b"; ears = "owl" },
  @{ id = "ryu-host"; accent = "#3d8a7a"; ears = "dragon" },
  @{ id = "tanuki-raconteur"; accent = "#8b6914"; ears = "tanuki" },
  @{ id = "komori-curator"; accent = "#2d2640"; ears = "bat" },
  @{ id = "shika-maiden"; accent = "#c4785a"; ears = "deer" },
  @{ id = "tori-navigator"; accent = "#5b8fd4"; ears = "bird" },
  @{ id = "panda-patissier"; accent = "#7a9e6a"; ears = "panda" },
  @{ id = "ferret-idol"; accent = "#9b7ed9"; ears = "ferret" }
)

$outDir = Join-Path (Split-Path $PSScriptRoot -Parent) "public\guides"
New-Item -ItemType Directory -Force -Path $outDir | Out-Null

foreach ($g in $guides) {
  $svg = @"
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 360 480" role="img">
  <defs>
    <linearGradient id="bg" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0%" stop-color="#2a1f14"/>
      <stop offset="100%" stop-color="#1a120c"/>
    </linearGradient>
  </defs>
  <rect width="360" height="480" fill="url(#bg)"/>
  <ellipse cx="180" cy="420" rx="120" ry="24" fill="#000" opacity="0.25"/>
  <circle cx="180" cy="200" r="95" fill="#ffe8d6"/>
  <ellipse cx="180" cy="230" rx="70" ry="80" fill="#fff5eb"/>
  <circle cx="130" cy="155" r="28" fill="#ffe8d6"/>
  <circle cx="230" cy="155" r="28" fill="#ffe8d6"/>
  <ellipse cx="155" cy="185" rx="18" ry="22" fill="#2d2018"/>
  <ellipse cx="205" cy="185" rx="18" ry="22" fill="#2d2018"/>
  <circle cx="160" cy="180" r="6" fill="#fff"/>
  <circle cx="210" cy="180" r="6" fill="#fff"/>
  <path d="M165 210 Q180 225 195 210" stroke="#c4785a" stroke-width="3" fill="none"/>
  <rect x="95" y="95" width="50" height="40" rx="20" fill="$($g.accent)" opacity="0.9"/>
  <rect x="215" y="95" width="50" height="40" rx="20" fill="$($g.accent)" opacity="0.9"/>
  <text x="180" y="450" text-anchor="middle" fill="#d4a574" font-size="14" font-family="sans-serif">立绘占位 · $($g.id)</text>
</svg>
"@
  Set-Content -Path (Join-Path $outDir "$($g.id).svg") -Value $svg -Encoding UTF8
}
Write-Host "Wrote $($guides.Count) SVG placeholders to $outDir"
