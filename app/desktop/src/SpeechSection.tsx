// Settings → Speech (JS3, Ali's OK U6): "Always use Qwen3-ASR". Off: Arabic voice notes go to Jais-ASR (when it is
// downloaded), English ones to Qwen3-ASR. Rust decides and keeps the choice (src-tauri/src/jais_engine.rs).
import { useEffect, useState } from "react";
import { jaisAlwaysQwen, jaisView, type JaisView } from "./transcriber";
import { t, type Lang } from "./i18n";

export function SpeechSection({ lang }: { lang: Lang }) {
  const [v, setV] = useState<JaisView | null>(null);
  useEffect(() => { jaisView().then(setV).catch(() => {}); }, []);
  if (!v) return null;
  return (
    <section className="card" aria-labelledby="set-speech" data-testid="set-speech">
      <h2 id="set-speech">🎙 {t(lang, "sp.title")}</h2>
      {v.engine ? (
        <label className="setrow">
          <input type="checkbox" checked={v.always_qwen} onChange={(e) => jaisAlwaysQwen(e.target.checked).then(setV).catch(() => {})} data-testid="sp-always-qwen" />
          <span className="grow"><b>{t(lang, "sp.alwaysQwen")}</b><br /><span className="mute small">{t(lang, "sp.alwaysQwenHint")}</span></span>
        </label>
      ) : <p className="mute small">{t(lang, "sp.noJais")}</p>}
    </section>
  );
}
