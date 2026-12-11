// RR1/RR3 + RM3: each camera angle stands inside the room's reach at eye height and looks at the kitchen (down a
// little, never away); Best really is the higher quality; the materials the AI picks are kept only when they are in
// the library for that use (Ali's own included), so an invented id can never reach the cutting list.
import { describe, expect, it } from "vitest";
import { ANGLES, cameraFor, QUALITY, usedMaterials } from "../src/studio/render";
import { example } from "../src/studio/layout";
import { parseMaterials } from "../src/studio/ai";
import { setOwnMaterials, type Material } from "../src/studio/units";

describe("render settings", () => {
  it("every angle looks at the kitchen from eye height", () => {
    const d = example();
    for (const room of [{ a: 3200, b: 2400 }, { a: 5400, b: 0 }, { a: 1800, b: 3600 }]) {
      const dd = { ...d, room: { ...d.room, ...room } };
      for (const a of ANGLES) {
        const c = cameraFor(a, dd);
        const [x, y, z] = c.at, [lx, ly, lz] = c.look;
        expect(y, a).toBeGreaterThanOrEqual(1.5); expect(y, a).toBeLessThanOrEqual(1.8);
        expect(ly, a).toBeLessThan(y);                           // looks a little down, at the worktops
        expect(lx * 1000, a).toBeLessThanOrEqual(room.a);         // at something inside the room
        expect(Math.hypot(lx - x, lz - z), a).toBeGreaterThan(1); // not at its own feet
        expect(lz, a).toBeLessThan(z);                            // towards wall A, not away from it
        expect(c.fov).toBeGreaterThanOrEqual(45); expect(c.fov).toBeLessThanOrEqual(70);
      }
    }
  });
  it("Best is the highest quality: more passes, more bounces, bigger", () => {
    expect(QUALITY.best.samples).toBeGreaterThanOrEqual(10 * QUALITY.quick.samples);
    expect(QUALITY.best.bounces).toBeGreaterThan(QUALITY.quick.bounces);
    expect(QUALITY.best.scale).toBeGreaterThan(QUALITY.quick.scale);
  });
  it("the render waits for every material the design uses", () => {
    expect(usedMaterials(example(), "marble").sort()).toEqual(["marble", "oak18", "white18"]);
  });
});

describe("say the materials (RM3)", () => {
  it("keeps only ids in the library, for the right use", () => {
    expect(parseMaterials('Sure! {"front":"walnut18","carcass":"grey18","top":"marble","handles":false}')).toEqual({ front: "walnut18", carcass: "grey18", top: "marble", handles: false });
    // invented, or the right id for the wrong place → dropped
    expect(parseMaterials('{"front":"teak99","carcass":"walnut18","top":"oak18","handles":null}')).toBeNull();
    expect(parseMaterials('{"front":"marble","carcass":"white18"}')).toEqual({ front: null, carcass: "white18", top: null, handles: null });
    expect(parseMaterials("no json here")).toBeNull();
    const ash = { id: "own-ash", name: "Ash", use: "front", t: 18, color: "#c8b08a", grain: true, rough: 0.5 } as Material;
    expect(parseMaterials('{"front":"own-ash"}')).toBeNull();        // not in the library yet
    setOwnMaterials([ash]);
    expect(parseMaterials('{"front":"own-ash"}')?.front).toBe("own-ash"); // Ali's own: yes
    setOwnMaterials([]);
  });
});
