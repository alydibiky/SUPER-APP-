// Talks to the Rust side of the app. In a normal browser (for previews and screenshots) there is no
// Rust side, so a clearly labelled preview status is used instead. It is never shown inside the real app.
import { invoke } from "@tauri-apps/api/core";

export type EngineState = "not_installed" | "starting" | "ready" | "restarting" | "gave_up" | "stopped";
export type EventKind = "started" | "healthy" | "exited" | "stoppedAnswering" | "neverHealthy" | "restarting" | "gaveUp" | "stopped" | "notInstalled";

export interface EngineEvent { at_ms: number; kind: EventKind; after_ms?: number }

export interface EngineStatus {
  state: EngineState;
  after_ms: number;
  restarts: number;
  used_mb: number;
  budget_mb: number;
  models: string[];
  events: EngineEvent[];
  preview?: boolean;
}

export const inTauri = (): boolean => typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;

export async function getStatus(): Promise<EngineStatus> {
  if (inTauri()) return invoke<EngineStatus>("engine_status");
  return previewStatus();
}

export async function tryAgain(): Promise<void> {
  if (inTauri()) await invoke("engine_try_again");
}

function previewStatus(): EngineStatus {
  let want: EngineState = "ready";
  try {
    const q = new URLSearchParams(window.location.search).get("engine");
    if (q && ["not_installed", "starting", "ready", "restarting", "gave_up", "stopped"].includes(q)) want = q as EngineState;
  } catch { /* keep default */ }
  const events: EngineEvent[] =
    want === "not_installed" ? [{ at_ms: 0, kind: "notInstalled" }]
    : want === "gave_up" ? [{ at_ms: 0, kind: "started" }, { at_ms: 900, kind: "exited" }, { at_ms: 900, kind: "gaveUp" }]
    : [{ at_ms: 0, kind: "started" }, { at_ms: 1_850, kind: "healthy" }];
  return { state: want, after_ms: want === "restarting" ? 4000 : 0, restarts: 0, used_mb: 0, budget_mb: 96 * 1024, models: [], events, preview: true };
}
