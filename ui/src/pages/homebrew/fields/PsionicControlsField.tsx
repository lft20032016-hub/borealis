import type { PsionicPlayControl } from "../../../api/types/character";

interface Props {
  id: string;
  value: unknown;
  onChange: (value: PsionicPlayControl[]) => void;
}

const controlsOf = (value: unknown): PsionicPlayControl[] =>
  Array.isArray(value) ? value.filter((v): v is PsionicPlayControl =>
    !!v && typeof v === "object" && typeof v.id === "string" &&
    typeof v.label === "string" && ["dice", "tracker", "checkbox"].includes(v.kind),
  ) : [];

function nextId(rows: PsionicPlayControl[]): string {
  const used = new Set(rows.map((r) => r.id));
  let n = 1;
  while (used.has(`psionic-control-${n}`)) n += 1;
  return `psionic-control-${n}`;
}

/** Structured creator editor for the small set of controls shown on one Psionic Ability. */
export function PsionicControlsField({ id, value, onChange }: Props) {
  const rows = controlsOf(value);
  const update = (index: number, patch: Partial<PsionicPlayControl>) =>
    onChange(rows.map((row, i) => i === index ? { ...row, ...patch } as PsionicPlayControl : row));
  const changeKind = (index: number, kind: PsionicPlayControl["kind"]) => {
    const old = rows[index];
    if (!old) return;
    const common = { id: old.id, label: old.label, ...(old.description ? { description: old.description } : {}) };
    const next: PsionicPlayControl = kind === "dice"
      ? { ...common, kind, expression: "1d6" }
      : kind === "tracker"
        ? { ...common, kind, initial: 0 }
        : { ...common, kind, default_checked: false };
    onChange(rows.map((row, i) => i === index ? next : row));
  };
  return (
    <div id={id} className="hb-psionic-controls">
      {rows.map((row, index) => (
        <fieldset className="hb-psionic-control" key={row.id}>
          <legend>Control {index + 1}</legend>
          <label>Control type
            <select value={row.kind} onChange={(e) => changeKind(index, e.target.value as PsionicPlayControl["kind"])}>
              <option value="dice">Dice button</option>
              <option value="tracker">Manual tracker</option>
              <option value="checkbox">Checkbox</option>
            </select>
          </label>
          <label>Label
            <input type="text" maxLength={60} value={row.label} onChange={(e) => update(index, { label: e.target.value })} />
          </label>
          <label>Description (optional)
            <input type="text" value={row.description ?? ""} onChange={(e) => update(index, { description: e.target.value || undefined })} />
          </label>
          {row.kind === "dice" && (
            <label>Dice expression
              <input type="text" value={row.expression} placeholder="e.g. 3d8" onChange={(e) => update(index, { expression: e.target.value })} />
            </label>
          )}
          {row.kind === "tracker" && (
            <div className="hb-psionic-control-values">
              <label>Starting value
                <input type="number" min={-9999} max={9999} value={row.initial ?? 0}
                  onChange={(e) => update(index, { initial: e.target.value === "" ? 0 : Number(e.target.value) })} />
              </label>
              <label>Maximum (optional)
                <input type="number" min={1} max={9999} value={row.maximum ?? ""}
                  onChange={(e) => update(index, { maximum: e.target.value === "" ? undefined : Number(e.target.value) })} />
              </label>
            </div>
          )}
          {row.kind === "checkbox" && (
            <label className="hb-psionic-check">
              <input type="checkbox" checked={row.default_checked ?? false}
                onChange={(e) => update(index, { default_checked: e.target.checked })} />
              Checked by default
            </label>
          )}
          <button type="button" className="btn btn-sm" onClick={() => onChange(rows.filter((_, i) => i !== index))}>Remove control</button>
        </fieldset>
      ))}
      <button type="button" className="btn btn-sm" onClick={() => onChange([...rows, { id: nextId(rows), kind: "dice", label: "New roll", expression: "1d6" }])}>
        Add control
      </button>
    </div>
  );
}
