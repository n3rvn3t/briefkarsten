import type { Folder, Message, MessageSummary } from "./types";

// Im Tauri-Fenster gehen Aufrufe ans Rust-Backend. Im normalen Browser
// (`npm run dev` ohne Tauri) liefert ein kleiner Mock Daten für UI-Arbeit.
const inTauri = typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;

async function call<T>(cmd: string, args?: Record<string, unknown>): Promise<T> {
  if (inTauri) {
    const { invoke } = await import("@tauri-apps/api/core");
    return invoke<T>(cmd, args);
  }
  const { mock } = await import("./mock");
  return mock(cmd, args) as T;
}

export const listFolders = () => call<Folder[]>("list_folders");
export const listMessages = (folder: string) => call<MessageSummary[]>("list_messages", { folder });
export const getMessage = (folder: string, id: string) => call<Message>("get_message", { folder, id });
