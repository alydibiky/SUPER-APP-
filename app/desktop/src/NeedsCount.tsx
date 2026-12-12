// The number on "Needs you" in the side bar (DU-U1): how many messages wait for Ali; nothing when none.
import { listen } from "@tauri-apps/api/event";
import { useEffect, useState } from "react";
import { duetView } from "./duet";
import { inTauri } from "./engine";

export function NeedsCount() {
  const [n, setN] = useState(0);
  useEffect(() => {
    const load = () => void duetView().then((v) => setN(v.on ? v.needs.length : 0)).catch(() => {});
    load();
    const i = setInterval(load, 60_000);
    let un: (() => void) | undefined;
    if (inTauri()) void listen("duet_changed", load).then((u) => { un = u; });
    return () => { clearInterval(i); un?.(); };
  }, []);
  return n > 0 ? <span className="badge" aria-label={`${n}`} data-testid="needs-count">{n}</span> : null;
}
