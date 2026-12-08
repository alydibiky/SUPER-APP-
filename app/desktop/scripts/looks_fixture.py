"""DS3 screenshots: real pictures from the real design engine for the browser preview (never in the app).
Ali's fleet deck for Al-Sayer Group: the first slide in the looks the app would show (round 1, "3 more",
the mix of Nile gold colours + Site steel style), and the full deck's slides for the file card.
The per-brand crane counts are SAMPLE numbers (marked so on the slide); the quote is 1,200.000 × 5 + 350.000.
Usage: python3 -I scripts/looks_fixture.py <out.json>
"""
import json
import os
import sys
import tempfile

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "..", "sidecar", "files"))
import maker  # noqa: E402

DECK = {"type": "pptx", "name": "Fleet Al-Sayer", "design": {"theme": "nile", "mood": "heavy, trustworthy"}, "slides": [
    {"layout": "title", "kicker": "Adrighem and Aldibiki", "title": "Our crane fleet for Al-Sayer Group", "sub": "Cranes from 20 to 500 t · operators included"},
    {"layout": "big", "kicker": "The quote", "big": "6,350.000 KWD", "title": "LTM 1100 for 5 days, with transport", "parts": "1,200.000 × 5 days + 350.000 transport"},
    {"layout": "chart", "title": "Liebherr and XCMG are most of the fleet (sample numbers)", "chart": {"type": "bar", "rows": [["Liebherr", 6], ["XCMG", 5], ["Sany", 4], ["Grove", 3], ["Demag", 2]]}},
    {"layout": "process", "title": "How a lift runs", "steps": ["Ask", "Quote", "Site visit", "Lift", "Invoice"], "highlight": 3},
    {"layout": "three", "title": "Why us", "items": [{"value": "150", "label": "people", "icon": "users"}, {"value": "8", "label": "brands", "icon": "tag"}, {"value": "500 t", "label": "biggest crane", "icon": "weight"}]},
    {"layout": "closing", "title": "Thank you", "sub": "Adrighem and Aldibiki"}]}


def main(out: str) -> None:
    d = tempfile.mkdtemp()
    looks, seen = [], set()
    for shown, first in [([], []), (["nile", "steel", "blueprint"], []), ([], ["nile+steel"])]:
        r = maker.looks(DECK, d, shown, first)
        assert r["ok"], r
        for lk in r["looks"]:
            if lk["look"] not in seen:
                seen.add(lk["look"])
                looks.append(lk)
    cards = {}
    for lk in ("nile", "nile+steel"):
        made = maker.build({**DECK, "_look": lk}, d)
        assert made["ok"] and made["design"]["pass"], made.get("design", made)
        cards[lk] = made["pictures"]
    with open(out, "w", encoding="utf-8") as h:
        json.dump({"looks": looks, "cards": cards}, h)
    print("looks:", [x["look"] for x in looks], "cards:", {k: len(v) for k, v in cards.items()})


if __name__ == "__main__":
    main(sys.argv[1])
