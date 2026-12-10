// SH2: the phone's copy of the file rule is the laptop's (phone_inbox.rs file_kind / file_dests; the same names are
// checked in src-tauri/tests/phone_file_dest.rs), a mixed share only offers places every file may go, and the note
// the laptop sends back turns into words.
import { describe, expect, it } from "vitest";
import { fileDests, fileKind, noteLine, sharedDests } from "../src/mobile";

describe("where shared files go", () => {
  it("same kinds as the laptop", () => {
    for (const [n, k] of [["a.pdf", "pdf"], ["b.M4A", "audio"], ["c.docx", "doc"], ["d.csv", "doc"], ["e.zip", "other"], ["f.pdf.exe", "other"], [".pdf", "pdf"], ["g.", "other"], ["no ending", "other"]] as const) {
      expect([n, fileKind(n)]).toEqual([n, k]);
    }
    expect(fileDests("Liebherr load chart.PDF")).toEqual(["pdf", "library", "ask", "save"]);
    expect(fileDests("PTT-20261210-WA0001.opus")).toEqual(["transcriber", "ask", "save"]);
    expect(fileDests("Price list 2026.xlsx")).toEqual(["library", "ask", "save"]);
    expect(fileDests("site.jpg.exe")).toEqual(["ask", "save"]);
  });
  it("a mixed share offers only what fits every file", () => {
    expect(sharedDests(["a.pdf", "b.docx"])).toEqual(["library", "ask", "save"]);
    expect(sharedDests(["a.pdf", "v.opus"])).toEqual(["ask", "save"]);
    expect(sharedDests([])).toEqual([]);
  });
  it("the laptop's note in words", () => {
    expect(noteLine("pdf:quote.pdf")).toEqual({ key: "mb.nPdf", f: "quote.pdf" });
    expect(noteLine("ask:a.zip")).toEqual({ key: "mb.nAsk", f: "a.zip" });
    expect(noteLine("transcriber:PTT.opus")).toEqual({ key: "mb.nTranscriber", f: "PTT.opus" });
    expect(noteLine("saved:notes.docx|library_failed")).toEqual({ key: "mb.nSavedFailed", f: "notes.docx" });
    expect(noteLine("saved:x.pdf")).toEqual({ key: "mb.nSaved", f: "x.pdf" });
  });
});
