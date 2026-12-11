// MC1: the screen's small parts (the laptop's rules are tested in src-tauri/tests/mcp_desk.rs).
import { describe, expect, it } from "vitest";
import { looksLikeKey, splitArgs } from "../src/mcp";
import { mcpKindWords, toolDoneLine } from "../src/toolsText";

describe("outside tools", () => {
  it("splits a command line like a shell, quotes kept together", () => {
    expect(splitArgs('npx -y @notionhq/notion-mcp-server@2.6.1')).toEqual(["npx", "-y", "@notionhq/notion-mcp-server@2.6.1"]);
    expect(splitArgs(`python "C:\\My tools\\server.py"  --root ''`)).toEqual(["python", "C:\\My tools\\server.py", "--root", ""]);
  });
  it("catches a key typed into the command (same rule as the laptop)", () => {
    for (const k of ["--token ntn_abc", "ghp_x", "https://x.com/?token=1", "Ab12Cd34Ef56Gh78Ij90Kl12Mn34Op56Qr"]) expect(looksLikeKey(k)).toBe(true);
    for (const k of ["npx -y @notionhq/notion-mcp-server@2.6.1", "https://api.githubcopilot.com/mcp/", "-y"]) expect(looksLikeKey(k)).toBe(false);
  });
  it("says what a step does in plain words, and why it didn't run", () => {
    expect(mcpKindWords("en", "delete")).toBe("deletes something there");
    expect(mcpKindWords("en", "nonsense")).toBe("may change something (its name doesn't say)");
    const n = { tool: "outside_tool", ok: false, input: "Notion · API-post-page" };
    expect(toolDoneLine("en", { ...n, output: "refused:ali_said_no" })).toContain("not done, you said No");
    expect(toolDoneLine("en", { ...n, output: "refused:read_only" })).toContain("not run (read only)");
    expect(toolDoneLine("en", { ...n, ok: true, output: "done" })).toContain(": done");
  });
});
