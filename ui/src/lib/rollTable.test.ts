import { describe, it, expect } from "vitest";
import { rollExpr } from "./dice";
import { rollTableResult, validateRollTable } from "./rollTable";

describe("custom roll table", () => {
  const rows = [{ min: 2, max: 4, result: "Quiet" }, { min: 5, max: 12, result: "Bright" }];
  it("supports multiple dice, inclusive endpoints and deterministic result lookup", () => {
    const { expr, error } = validateRollTable("2d6", rows);
    expect(error).toBeNull();
    expect(rollTableResult(rows, rollExpr(expr!, () => 2).total)).toBe("Quiet");
    expect(rollTableResult(rows, rollExpr(expr!, () => 6).total)).toBe("Bright");
    expect(rollTableResult(rows, 5)).toBe("Bright");
  });
  it("rejects gaps, overlaps, empty results, invalid dice and noninteger ranges", () => {
    for (const invalid of [
      [{ min: 2, max: 4, result: "A" }, { min: 6, max: 12, result: "B" }],
      [{ min: 2, max: 5, result: "A" }, { min: 5, max: 12, result: "B" }],
      [{ min: 2, max: 12, result: "" }],
      [{ min: 2.5, max: 12, result: "A" }],
    ]) expect(validateRollTable("2d6", invalid).expr).toBeNull();
    expect(validateRollTable("1d0", rows).expr).toBeNull();
    expect(validateRollTable("3", rows).expr).toBeNull();
  });
  it("supports modifiers and negative totals", () => {
    expect(validateRollTable("1d4-5", [{ min: -4, max: -1, result: "A" }]).error).toBeNull();
  });
});
