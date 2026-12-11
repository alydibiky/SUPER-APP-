// Screen helper ↔ the laptop (src-tauri/src/screen_desk.rs: the picture, the box cut out, the model's box checked).
// Outside the app a drawn sample screen (a settings window) stands in, so the helper can be seen and tested.
import { invoke } from "@tauri-apps/api/core";
import { inTauri } from "./engine";

export interface Rect { x: number; y: number; w: number; h: number }
export function isScreenWindow(): boolean {
  if (typeof window === "undefined") return false;
  const label = (window as unknown as { __TAURI_INTERNALS__?: { metadata?: { currentWindow?: { label?: string } } } }).__TAURI_INTERNALS__?.metadata?.currentWindow?.label;
  return label === "screen" || new URLSearchParams(location.search).has("screen");
}
function sample(): { w: number; h: number; png: string } {
  const c = document.createElement("canvas"); c.width = 1280; c.height = 800; const g = c.getContext("2d")!;
  g.fillStyle = "#1f5f99"; g.fillRect(0, 0, 1280, 800); g.fillStyle = "#f3f3f3"; g.fillRect(140, 80, 1000, 620);
  g.fillStyle = "#e5e5e5"; g.fillRect(140, 80, 260, 620); g.fillStyle = "#222"; g.font = "22px sans-serif"; g.fillText("Settings", 170, 130);
  ["System", "Bluetooth & devices", "Network", "Apps", "Accounts"].forEach((t, i) => { g.fillStyle = i === 0 ? "#cfe3f7" : "#e5e5e5"; g.fillRect(160, 170 + i * 50, 220, 40); g.fillStyle = "#222"; g.font = "17px sans-serif"; g.fillText(t, 175, 196 + i * 50); });
  g.font = "26px sans-serif"; g.fillText("System", 440, 140);
  ["Display", "Sound", "Notifications", "Storage", "About"].forEach((t, i) => { g.fillStyle = "#fff"; g.fillRect(430, 170 + i * 70, 680, 58); g.fillStyle = "#222"; g.font = "18px sans-serif"; g.fillText(t, 450, 205 + i * 70); });
  g.fillStyle = "#c42b1c"; g.fillRect(450, 640, 560, 40); g.fillStyle = "#fff"; g.fillText("Disk C: is almost full (1.2 GB free)", 470, 666);
  return { w: 1280, h: 800, png: c.toDataURL("image/png").split(",")[1] };
}
export const screenPicture = () => (inTauri() ? invoke<{ w: number; h: number; png: string }>("screen_picture") : Promise.resolve(sample()));
export const screenAsk = (rect: Rect, question: string) => (inTauri() ? invoke<string>("screen_ask", { rect, question })
  : Promise.resolve("Your C: drive is almost full: only 1.2 GB is free. Open Storage and use Cleanup recommendations to free space."));
export const screenFind = (target: string) => (inTauri() ? invoke<Rect | null>("screen_find", { target }) : Promise.resolve(/storage|space|disk/i.test(target) ? { x: 430, y: 380, w: 680, h: 58 } : null));
export const screenAgain = () => (inTauri() ? invoke<boolean>("screen_again") : Promise.resolve(true));
export const screenClose = () => (inTauri() ? invoke<void>("screen_close") : Promise.resolve());
export const screenStart = () => (inTauri() ? invoke<void>("screen_start") : Promise.resolve());
/** A box drawn on the shown picture (CSS pixels) → the screen's own pixels. */
export function toScreen(r: Rect, shownW: number, realW: number): Rect {
  const k = realW / shownW;
  return { x: Math.round(r.x * k), y: Math.round(r.y * k), w: Math.max(1, Math.round(r.w * k)), h: Math.max(1, Math.round(r.h * k)) };
}
