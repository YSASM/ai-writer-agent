export type SceneId =
  | "tavern"
  | "campus"
  | "church"
  | "wasteland"
  | "forest"
  | "night-market"
  | "library";

export interface SceneOption {
  id: SceneId;
  label: string;
  hint: string;
  /** optional Gemini-generated texture under public/scenes/ */
  image?: string;
}

export const SCENE_STORAGE_KEY = "ai-writer-scene-background";

export const SCENE_OPTIONS: SceneOption[] = [
  {
    id: "tavern",
    label: "酒馆",
    hint: "暖灯与木吧台",
    image: "/scenes/tavern.webp",
  },
  {
    id: "campus",
    label: "校园",
    hint: "午后教室与樱花道",
    image: "/scenes/campus.webp",
  },
  {
    id: "church",
    label: "教堂",
    hint: "彩窗与石拱廊",
    image: "/scenes/church.webp",
  },
  {
    id: "wasteland",
    label: "废土",
    hint: "锈色天空与断墙",
    image: "/scenes/wasteland.webp",
  },
  {
    id: "forest",
    label: "林间",
    hint: "萤火与深绿苔痕",
    image: "/scenes/forest.webp",
  },
  {
    id: "night-market",
    label: "夜市",
    hint: "霓虹雨巷与招牌",
    image: "/scenes/night-market.webp",
  },
  {
    id: "library",
    label: "书斋",
    hint: "古籍架与台灯",
    image: "/scenes/library.webp",
  },
];

export function loadStoredScene(): SceneId {
  try {
    const raw = localStorage.getItem(SCENE_STORAGE_KEY);
    if (raw && SCENE_OPTIONS.some((s) => s.id === raw)) {
      return raw as SceneId;
    }
  } catch {
    /* ignore */
  }
  return "tavern";
}

export function storeScene(id: SceneId) {
  localStorage.setItem(SCENE_STORAGE_KEY, id);
}

export function sceneCssVars(id: SceneId): Record<string, string> {
  const map: Record<SceneId, Record<string, string>> = {
    tavern: {
      "--scene-accent": "#c9a227",
      "--scene-glow": "rgba(201, 162, 39, 0.12)",
      "--scene-panel": "rgba(44, 36, 25, 0.92)",
    },
    campus: {
      "--scene-accent": "#7eb8da",
      "--scene-glow": "rgba(126, 184, 218, 0.14)",
      "--scene-panel": "rgba(32, 42, 58, 0.9)",
    },
    church: {
      "--scene-accent": "#9b8ec4",
      "--scene-glow": "rgba(155, 142, 196, 0.16)",
      "--scene-panel": "rgba(28, 26, 42, 0.92)",
    },
    wasteland: {
      "--scene-accent": "#c47a4a",
      "--scene-glow": "rgba(196, 122, 74, 0.14)",
      "--scene-panel": "rgba(38, 30, 26, 0.93)",
    },
    forest: {
      "--scene-accent": "#6fa86f",
      "--scene-glow": "rgba(111, 168, 111, 0.14)",
      "--scene-panel": "rgba(22, 34, 28, 0.92)",
    },
    "night-market": {
      "--scene-accent": "#e878a8",
      "--scene-glow": "rgba(232, 120, 168, 0.12)",
      "--scene-panel": "rgba(24, 20, 36, 0.92)",
    },
    library: {
      "--scene-accent": "#d4b483",
      "--scene-glow": "rgba(212, 180, 131, 0.12)",
      "--scene-panel": "rgba(36, 30, 22, 0.93)",
    },
  };
  return map[id];
}
