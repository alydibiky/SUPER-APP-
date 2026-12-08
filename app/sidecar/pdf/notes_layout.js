// Where each note card goes in the margin (Ali's N5: "next to its sentence and given space"). ONE copy of this rule,
// used by the PDF screen and by pdf_notes.py when it prints the margin of a saved copy, so both always agree.
// cards: [{id, want, height}] — want = the top of the note's sentence; all in the same unit (points or pixels).
// Rules (checked on 10,000 generated pages by test_notes_layout.mjs):
//   1. cards keep the order of their sentences (ties: the order they were given);
//   2. a card sits at its sentence's height unless the card above is in the way: then just below it (gap apart);
//   3. cards never overlap and never start above the page;
//   4. if the last card would run past the bottom, cards are pulled up as little as needed (still in order);
//   5. if they can't all fit, nothing is hidden: "extra" says how much taller the margin must grow.
export function layOut(cards, pageHeight, gap) {
  const order = cards.map((c, i) => ({ ...c, i, want: Math.max(0, Number(c.want) || 0), height: Math.max(0, Number(c.height) || 0) }))
    .sort((a, b) => a.want - b.want || a.i - b.i);
  let bottom = -Infinity;
  for (const c of order) {           // push down
    c.top = Math.max(c.want, bottom + gap, 0);
    bottom = c.top + c.height;
  }
  let limit = pageHeight;
  for (let k = order.length - 1; k >= 0; k--) {   // pull up from the bottom, as little as needed
    const c = order[k];
    if (c.top + c.height > limit) c.top = Math.max(0, limit - c.height);
    limit = c.top - gap;
  }
  let prev = -Infinity;
  for (const c of order) {           // if pulling up made cards overlap at the top, push them down again
    c.top = Math.max(c.top, prev + gap, 0);
    prev = c.top + c.height;
  }
  const last = order.length ? order[order.length - 1] : null;
  const extra = last ? Math.max(0, last.top + last.height - pageHeight) : 0;
  return { cards: order.map(c => ({ id: c.id, top: c.top, height: c.height, want: c.want })), extra };
}
