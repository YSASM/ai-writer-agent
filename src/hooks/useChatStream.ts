import { useEffect } from "react";
import { listen } from "@tauri-apps/api/event";
import type { ChatStreamEvent } from "../lib/types";

export function useChatStream(
  onChunk: (chunk: string) => void,
  onDone: () => void,
) {
  useEffect(() => {
    let unlisten: (() => void) | undefined;
    listen<ChatStreamEvent>("chat-stream", (ev) => {
      if (ev.payload.done) {
        onDone();
      } else if (ev.payload.chunk) {
        onChunk(ev.payload.chunk);
      }
    }).then((fn) => {
      unlisten = fn;
    });
    return () => {
      unlisten?.();
    };
  }, [onChunk, onDone]);
}
