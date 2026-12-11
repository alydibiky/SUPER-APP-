// Files organizer: the AI's groups are read strictly (code does the moving; organizer.py cleans folder names again).
import { describe, expect, it } from "vitest";
import { parseGroups } from "../src/organize";

describe("files organizer: the AI's groups", () => {
  const names = ["IMG_1.jpg", "Invoice 1.pdf", "lesson-1.mp3"];
  it("keeps only real files, the first group for a file twice, drops empty names and bad JSON", () => {
    const a = 'Sure! {"groups":[{"name":"Site","files":["IMG_1.jpg","nope.pdf"]},{"name":"Bills","files":["Invoice 1.pdf","IMG_1.jpg"]},{"name":"  ","files":["lesson-1.mp3"]}]} done';
    expect(parseGroups(a, names)).toEqual({ "IMG_1.jpg": "Site", "Invoice 1.pdf": "Bills" });
    expect(parseGroups("no json here", names)).toEqual({});
    expect(parseGroups('{"groups":"x"}', names)).toEqual({});
    expect(parseGroups('{"groups":[{"name":"' + "x".repeat(100) + '","files":["lesson-1.mp3"]}]}', names)["lesson-1.mp3"]).toHaveLength(60);
  });
});
