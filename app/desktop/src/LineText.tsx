// N-E (Ali's OK 2026-12-08, U1/U4/U6): one line of a transcript, the same on every screen that shows one (the
// Transcriber, voice notes heard in a chat, WhatsApp / Telegram chat records; the phone app will use it too).
// Words the model doubted are coral and underlined; pressing one plays its line (the model gives times per line,
// not per word). The words are never changed: the pieces put back together are the text, letter for letter.
import { t, type Lang } from "./i18n";
import { isArabic, splitLine } from "./transcriber";

export function LineText({ lang, text, doubt, onPlay }: { lang: Lang; text: string; doubt?: number[]; onPlay?: () => void }) {
  const ar = isArabic(text);
  const hint = t(lang, "tr.wordHint");
  return (
    <span dir={ar ? "rtl" : "auto"} lang={ar ? "ar" : undefined}>
      {splitLine(text, doubt).map((p, i) => !p.doubt ? p.text
        : onPlay
          ? <button key={i} type="button" className="wd" title={hint} aria-label={`${p.text}: ${hint}`} onClick={onPlay} data-testid="tr-word">{p.text}</button>
          : <span key={i} className="wd" title={hint} data-testid="tr-word">{p.text}</span>)}
    </span>
  );
}
