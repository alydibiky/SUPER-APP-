// Types for notes_layout.js (the one copy of the notes-margin rule, used by the PDF screen and pdf_notes.py).
export interface LaneCard { id: string; want: number; height: number }
export interface PlacedCard { id: string; top: number; height: number; want: number }
export function layOut(cards: LaneCard[], pageHeight: number, gap: number): { cards: PlacedCard[]; extra: number };
