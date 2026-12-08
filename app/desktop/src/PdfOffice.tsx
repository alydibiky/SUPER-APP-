// 📄 PDF: the "Get LibreOffice" card for PDF → Word (see the note on the function).
import { useEffect, useState } from "react";
import { t, type Lang } from "./i18n";
import { askLine as officeAsk, failLine, progressLine, type OfficeStep } from "./officeText";
import { officeCancel, officeGet, officeOffer, officeStatus, onOffice, type Offer, type OfficeEvent } from "./office";

/** PDF → Word needs LibreOffice to check every page: the same steps as the chat's card (DOC-U4, office.ts):
 *  the size and licence → Download / Not now → progress → ready. Asks first, always. Its own copy so the PDF screen
 *  never edits ChatScreen.tsx (the main session works there); the logic and words are the shared office.ts / officeText.ts. */
export function PdfOfficeOffer({ lang, line }: { lang: Lang; line: string }) {
  const [step, setStep] = useState<OfficeStep>("offer");
  const [offer, setOffer] = useState<Offer | null>(null);
  const [ev, setEv] = useState<OfficeEvent | null>(null);
  const [err, setErr] = useState("");
  useEffect(() => {
    let off: (() => void) | null = null;
    let live = true;
    onOffice((e) => { if (!live) return; setEv(e); setStep(e.phase === "ready" ? "ready" : e.phase === "failed" ? "failed" : "downloading"); if (e.phase === "failed") setErr(e.error); })
      .then((f) => { if (live) off = f; else f(); });
    officeStatus().then((s) => { if (live && s.busy) setStep("downloading"); });
    return () => { live = false; off?.(); };
  }, []);
  if (step === "hidden" || !line) return null;
  const ask = () => { setErr(""); setStep("reading"); officeOffer().then((o) => { setOffer(o); setStep("ask"); }, (e) => { setErr(String(e)); setStep("failed"); }); };
  const go = () => { if (!offer) return; setStep("downloading"); setEv({ phase: "downloading", have: 0, total: offer.size, error: "" }); officeGet(offer).catch((e) => { setErr(String(e)); setStep("failed"); }); };
  return (
    <div className="officeoffer small" data-testid="office-offer" dir="auto">
      {step === "offer" && <><div className="mute">{line}</div>{<button className="ghost" onClick={ask} data-testid="office-get">{t(lang, "office.get")}</button>}</>}
      {step === "reading" && <div className="mute">{t(lang, "office.reading")}</div>}
      {step === "ask" && offer && (
        <><div data-testid="office-ask">{officeAsk(lang, offer)}</div>
          <div className="row"><button className="gold" onClick={go} data-testid="office-download">{t(lang, "office.download")}</button>
            <button className="ghost" onClick={() => setStep("hidden")} data-testid="office-notnow">{t(lang, "office.notNow")}</button></div></>
      )}
      {step === "downloading" && ev && (
        <><div data-testid="office-progress">{progressLine(lang, ev)}</div>
          <progress max={ev.total || 1} value={ev.have} />
          <button className="ghost" onClick={() => { officeCancel(); }} data-testid="office-cancel">{t(lang, "office.cancel")}</button></>
      )}
      {step === "ready" && <div className="check" data-testid="office-ready">{t(lang, "office.ready")}</div>}
      {step === "failed" && <><div className="coral" data-testid="office-failed">{failLine(lang, err)}</div><button className="ghost" onClick={ask} data-testid="office-retry">{t(lang, "office.tryAgain")}</button></>}
    </div>
  );
}
