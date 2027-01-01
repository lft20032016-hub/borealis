import { useState } from "react";
import { ABILITY_KEYS, type AbilityKey } from "../../api/contract";
import { ABILITY_LABEL } from "../../lib/format";
import { parseAbilityOption } from "./abilityOption";

type Option = { id: string; name: string; disabledReason?: string };
type Combination = { option: Option; picks: AbilityKey[]; amounts: number[] };

/** Keep the engine's exact legal option IDs; the controls only narrow its existing combinations. */
export function abilityCombinations(options: Option[]): Combination[] {
  return options.flatMap(option => {
    const parsed = parseAbilityOption(option.name);
    if (!parsed || Object.values(parsed).some(n => n <= 0)) return [];
    const picks = ABILITY_KEYS.filter(k => parsed[k]).sort((a,b) => parsed[b]! - parsed[a]!);
    return [{ option, picks, amounts: picks.map(k => parsed[k]!) }];
  });
}

export function AbilitySplitPicker({ options, onChoose }: { options: Option[]; onChoose: (id: string) => void }) {
  const combos = abilityCombinations(options).filter(c => !c.option.disabledReason);
  const shapes = [...new Map(combos.map(c => [c.amounts.join(","), c.amounts])).entries()];
  const [shape, setShape] = useState("");
  const [picks, setPicks] = useState<AbilityKey[]>([]);
  const amounts = shapes.find(([key]) => key === shape)?.[1] ?? [];
  // Equal increases are interchangeable. Permit any order of abilities in their equal-value group.
  const matches = (c: Combination, values: AbilityKey[]) => values.every((key, i) => c.picks.some((k,j) => key === k && c.amounts[j] === amounts[i]));
  const pool = combos.filter(c => c.amounts.join(",") === shape);
  const selected = picks.length === amounts.length && amounts.length > 0 ? pool.find(c => matches(c,picks)) : undefined;
  return <div className="pick-hint">
    <label>Ability score improvement <select value={shape} onChange={e => { setShape(e.target.value); setPicks([]); }}>
      <option value="">Choose point distribution</option>
      {shapes.map(([key, values]) => <option key={key} value={key}>{values.map(n => `+${n} ability`).join(" / ")}</option>)}
    </select></label>
    {amounts.map((amount,i) => <label key={i}>+{amount} ability {i+1} <select value={picks[i] ?? ""} disabled={i > picks.length} onChange={e => setPicks([...picks.slice(0,i), ...(e.target.value ? [e.target.value as AbilityKey] : [])])}>
      <option value="">Choose ability</option>
      {ABILITY_KEYS.filter(k => !picks.slice(0,i).includes(k) && pool.some(c => matches(c,[...picks.slice(0,i),k]))).map(k => <option key={k} value={k}>{ABILITY_LABEL[k]}</option>)}
    </select></label>)}
    <button type="button" className="btn btn-sm" disabled={!selected} onClick={() => { if(selected) onChoose(selected.option.id); }}>Apply improvement</button>
  </div>;
}
