// PC4: the red Stop in its own small window that stays on top of every app while PC control works.
import { invoke } from "@tauri-apps/api/core";

export const isPcStopWindow = () => (window as unknown as { __TAURI_INTERNALS__?: { metadata?: { currentWindow?: { label?: string } } } }).__TAURI_INTERNALS__?.metadata?.currentWindow?.label === "pcstop" || new URLSearchParams(location.search).has("pcstop");
export function PcStop() {
  return <button className="pc-stop pc-stop-win" onClick={() => void invoke("pc_stop").catch(() => {})} data-testid="pc-stop-win">■ Stop</button>;
}
