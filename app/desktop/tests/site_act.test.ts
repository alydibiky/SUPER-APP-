import { describe, expect, it } from "vitest";
import { toolDoneLine, toolWorkingLine } from "../src/toolsText";

// LC3: the website tools say honestly what ran
const note = (tool: string, output: string, ok = true) => ({ tool, ok, input: "Spare-parts supplier portal · 4 steps", output });
// the lines wrap names in direction isolates (for Arabic around them); compared without them
const bare = (s: string) => s.replace(/[\u2066-\u2069]/g, "");
describe("website tool lines", () => {
  it("says what ran, what waits and what was refused", () => {
    expect(bare(toolWorkingLine("en", note("site_act", "")))).toContain("Spare-parts supplier portal · 4 steps");
    expect(bare(toolDoneLine("en", note("site_act", "done 3 of 3")))).toContain(": done 3 of 3");
    expect(bare(toolDoneLine("en", note("site_act", "stopped: couldn't find “Send” (done 1 of 3)", false)))).toContain("couldn't find “Send”");
    expect(bare(toolDoneLine("en", note("site_act", "waiting", false)))).toContain("waiting for your Yes");
    expect(bare(toolDoneLine("en", note("site_act", "refused:payments_never", false)))).toContain("not done (payments never)");
    expect(bare(toolDoneLine("en", { ...note("read_site", "signed_out", false), input: "Tenders site" }))).toContain("sign in once");
    expect(bare(toolDoneLine("en", { ...note("read_site", "2140 letters"), input: "Tenders site" }))).toContain("Read");
  });
});
