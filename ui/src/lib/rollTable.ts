import { tryParseNotation, type DiceExpr } from "./dice";

export interface RollTableRow { min: number; max: number; result: string }

/** Validate inclusive ranges against every possible total of the expression. */
export function validateRollTable(expression: string, rows: RollTableRow[]): { expr: DiceExpr | null; error: string | null } {
  const expr = tryParseNotation(expression);
  if (!expr || !expr.terms.some(t => t.kind === "dice"))
    return { expr: null, error: "Enter a valid dice expression." };
  if (!Array.isArray(rows) || rows.length === 0 || rows.some(r => !r || !Number.isSafeInteger(r.min) ||
      !Number.isSafeInteger(r.max) || r.min > r.max || typeof r.result !== "string" || !r.result.trim()))
    return { expr: null, error: "Every row needs a valid inclusive range and result." };
  let min = 0, max = 0;
  for (const t of expr.terms) {
    if (t.kind === "flat") { min += t.value; max += t.value; }
    else if (t.sign === 1) { min += t.count; max += t.count * t.sides; }
    else { min -= t.count * t.sides; max -= t.count; }
  }
  const sorted = [...rows].sort((a,b) => a.min - b.min);
  let next = min;
  for (const r of sorted) {
    if (r.min !== next || r.max > max)
      return { expr: null, error: `Ranges must cover ${min}–${max} exactly, without gaps or overlaps.` };
    next = r.max + 1;
  }
  if (next !== max + 1)
    return { expr: null, error: `Ranges must cover ${min}–${max} exactly, without gaps or overlaps.` };
  return { expr, error: null };
}

export function rollTableResult(rows: RollTableRow[], total: number): string {
  return rows.find(r => total >= r.min && total <= r.max)?.result ?? "No matching result";
}
