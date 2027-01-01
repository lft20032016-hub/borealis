import { tryParseNotation } from "../../../lib/dice";
type Die = string;
type Recovery = "never" | "short_rest" | "long_rest";
type Step = { level: number; value: number | Die };
type ResourceTracking = {
  mode: "none" | "points_with_limit" | "scaling_dice";
  points?: { name: string; maximum: Step[]; spend_limit: Step[]; recovery: Recovery };
  scaling_dice?: { name?: string; cost_per_roll?: number; progression: Step[]; pool_enabled: boolean; pool_count: Step[]; recovery: Recovery };
};
type PsionicsData = Record<string, unknown> & { resource_tracking: ResourceTracking };
const DEFAULT: ResourceTracking = {
  mode: "none",
  points: { name: "Psionic Points", maximum: [{ level: 1, value: 2 }], spend_limit: [{ level: 1, value: 1 }], recovery: "long_rest" },
  scaling_dice: { progression: [{ level: 1, value: "d4" }], pool_enabled: false, pool_count: [{ level: 1, value: 2 }], recovery: "long_rest" },
};
const object = (v: unknown): Record<string, unknown> => v && typeof v === "object" && !Array.isArray(v) ? v as Record<string, unknown> : {};
const steps = (v: unknown, die = false): Step[] => Array.isArray(v) ? v.filter((x): x is Step => !!x && typeof x === "object" && Number.isInteger((x as Step).level) && (die ? !!tryParseNotation(String((x as Step).value)) : Number.isInteger(Number((x as Step).value)))) : [];
const recoveryLabel: Record<Recovery, string> = { never: "Manual only", short_rest: "Short Rest", long_rest: "Long Rest" };

/** Class-owned Psionics resource model. Progression rows are class levels, not character levels. */
export function PsionicsTrackingField({ id, value, onChange, generic = false }: { id: string; value: unknown; onChange: (v: PsionicsData) => void; generic?: boolean }) {
  const raw = object(value);
  const trackingRaw = object(raw.resource_tracking);
  const mode = (["none", "points_with_limit", "scaling_dice"].includes(String(trackingRaw.mode)) ? trackingRaw.mode : "none") as ResourceTracking["mode"];
  const pointsRaw = object(trackingRaw.points ?? (generic ? { ...DEFAULT.points, name: "Points" } : DEFAULT.points));
  const diceRaw = object(trackingRaw.scaling_dice ?? DEFAULT.scaling_dice);
  const points: NonNullable<ResourceTracking["points"]> = {
    name: typeof pointsRaw.name === "string" ? pointsRaw.name : generic ? "Points" : "Psionic Points",
    maximum: steps(pointsRaw.maximum).length ? steps(pointsRaw.maximum) : DEFAULT.points!.maximum,
    spend_limit: steps(pointsRaw.spend_limit).length ? steps(pointsRaw.spend_limit) : DEFAULT.points!.spend_limit,
    recovery: (["never", "short_rest", "long_rest"].includes(String(pointsRaw.recovery)) ? pointsRaw.recovery : "long_rest") as Recovery,
  };
  const scaling: NonNullable<ResourceTracking["scaling_dice"]> = {
    ...(typeof diceRaw.name === "string" ? { name: diceRaw.name } : {}),
    ...(Number.isInteger(diceRaw.cost_per_roll) && Number(diceRaw.cost_per_roll) > 0 ? { cost_per_roll: Number(diceRaw.cost_per_roll) } : {}),
    progression: steps(diceRaw.progression, true).length ? steps(diceRaw.progression, true) : DEFAULT.scaling_dice!.progression,
    pool_enabled: diceRaw.pool_enabled === true,
    pool_count: steps(diceRaw.pool_count).length ? steps(diceRaw.pool_count) : DEFAULT.scaling_dice!.pool_count,
    recovery: (["never", "short_rest", "long_rest"].includes(String(diceRaw.recovery)) ? diceRaw.recovery : "long_rest") as Recovery,
  };
  // Keep sibling class Psionics metadata (for example order_progression) intact.
  const emit = (next: Partial<ResourceTracking>) => onChange({
    ...raw,
    resource_tracking: { ...trackingRaw, mode, points, scaling_dice: scaling, ...next },
  } as PsionicsData);
  const updateStep = (list: Step[], index: number, patch: Partial<Step>) => list.map((row, i) => i === index ? { ...row, ...patch } : row);
  const renderRows = (label: string, rows: Step[], die: boolean, onRows: (v: Step[]) => void) => (
    <fieldset className="hb-psionic-control">
      <legend>{label}</legend>
      {rows.map((row, index) => <div className="hb-psionic-control-values" key={index}>
        <label>Class level
          <input type="number" min={1} max={20} step={1} value={row.level} onChange={(e) => onRows(updateStep(rows, index, { level: Math.max(1, Math.min(20, Math.trunc(Number(e.target.value) || 1))) }))} />
        </label>
        <label>{die ? "Die" : "Value"}
          {die && generic ? <input aria-label="Dice expression" key={String(row.value)} defaultValue={String(row.value)} placeholder="2d20" onBlur={(e) => {
            if (tryParseNotation(e.target.value)) onRows(updateStep(rows, index, { value: e.target.value }));
            else e.target.value = String(row.value);
          }} /> : die ? <select value={String(row.value)} onChange={(e) => onRows(updateStep(rows, index, { value: e.target.value as Die }))}>
            {(["d4","d6","d8","d10","d12","d20"] as Die[]).map((d) => <option key={d}>{d}</option>)}
          </select> : <input type="number" min={0} max={999} step={1} value={Number(row.value)} onChange={(e) => onRows(updateStep(rows, index, { value: Math.max(0, Math.min(999, Math.trunc(Number(e.target.value) || 0))) }))} />}
        </label>
        <button type="button" className="btn btn-sm" disabled={rows.length <= 1} onClick={() => onRows(rows.filter((_, i) => i !== index))}>Remove</button>
      </div>)}
      <button type="button" className="btn btn-sm" onClick={() => onRows([...rows, { level: Math.min(20, Math.max(1, ...rows.map((r) => r.level)) + 1), value: die ? "d6" : 1 }])}>Add progression row</button>
    </fieldset>
  );
  return <div id={id} className="hb-psionic-controls">
    <label>Tracking mode
      <select value={mode} onChange={(e) => emit({ mode: e.target.value as ResourceTracking["mode"] })}>
        <option value="none">No class-level tracker</option>
        <option value="points_with_limit">Points with a limit</option>
        <option value="scaling_dice">Scaling Dice</option>
      </select>
    </label>
    {mode === "points_with_limit" && <>
      <label>Pool name <input value={points.name} maxLength={60} onChange={(e) => emit({ points: { ...points, name: e.target.value } })} /></label>
      {renderRows("Maximum points by class level", points.maximum, false, (maximum) => emit({ points: { ...points, maximum } }))}
      {renderRows("Maximum points per activation by class level", points.spend_limit, false, (spend_limit) => emit({ points: { ...points, spend_limit } }))}
      <label>Recovery
        <select value={points.recovery} onChange={(e) => emit({ points: { ...points, recovery: e.target.value as Recovery } })}>
          {Object.entries(recoveryLabel).map(([v, label]) => <option key={v} value={v}>{label}</option>)}
        </select>
      </label>
    </>}
    {mode === "scaling_dice" && <>
      {generic && <label>Dice / pool name<input value={scaling.name ?? ""} placeholder="Scaling dice" onChange={(e) => emit({ scaling_dice: { ...scaling, name: e.target.value } })} /></label>}
      {renderRows("Die size by class level", scaling.progression, true, (progression) => emit({ scaling_dice: { ...scaling, progression } }))}
      <label><input type="checkbox" checked={scaling.pool_enabled} onChange={(e) => emit({ scaling_dice: { ...scaling, pool_enabled: e.target.checked } })} /> Track an expendable dice pool</label>
      {scaling.pool_enabled && <>
        {generic && <label>Pool uses spent per roll<input type="number" min={1} max={999} value={scaling.cost_per_roll ?? 1} onChange={(e) => emit({ scaling_dice: { ...scaling, cost_per_roll: Math.max(1, Math.min(999, Math.trunc(Number(e.target.value) || 1))) } })} /></label>}
        {renderRows("Available dice by class level", scaling.pool_count, false, (pool_count) => emit({ scaling_dice: { ...scaling, pool_count } }))}
        <label>Pool recovery
          <select value={scaling.recovery} onChange={(e) => emit({ scaling_dice: { ...scaling, recovery: e.target.value as Recovery } })}>
            {Object.entries(recoveryLabel).map(([v, label]) => <option key={v} value={v}>{label}</option>)}
          </select>
        </label>
      </>}
    </>}
  </div>;
}
