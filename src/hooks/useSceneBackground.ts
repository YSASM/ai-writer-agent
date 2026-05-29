import { useCallback, useEffect, useState } from "react";
import {
  loadStoredScene,
  storeScene,
  sceneCssVars,
  type SceneId,
} from "../lib/sceneBackgrounds";

export function useSceneBackground() {
  const [sceneId, setSceneIdState] = useState<SceneId>(() => loadStoredScene());

  const setSceneId = useCallback((id: SceneId) => {
    setSceneIdState(id);
    storeScene(id);
  }, []);

  useEffect(() => {
    const vars = sceneCssVars(sceneId);
    const root = document.documentElement;
    for (const [k, v] of Object.entries(vars)) {
      root.style.setProperty(k, v);
    }
    root.style.setProperty("--tavern-amber", vars["--scene-accent"]);
    root.style.setProperty("--tavern-panel", vars["--scene-panel"]);
    root.dataset.scene = sceneId;
    return () => {
      for (const k of Object.keys(vars)) {
        root.style.removeProperty(k);
      }
      root.style.removeProperty("--tavern-amber");
      root.style.removeProperty("--tavern-panel");
      delete root.dataset.scene;
    };
  }, [sceneId]);

  return { sceneId, setSceneId };
}
