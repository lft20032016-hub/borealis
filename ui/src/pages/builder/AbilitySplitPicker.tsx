import { useState } from "react";
import { Expander, Icon } from "../../components";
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

type Choice = { id: string; label: string };
const distributionLabel = (amounts: number[]) => `Ability Score Increase ${amounts.map(n => `+${n}`).join(", ")}`;

function AbilityStep({ title, choices, value, open, onToggle, onPick }: {
  title: string; choices: Choice[]; value?: string; open: boolean;
  onToggle: (open: boolean) => void; onPick: (id: string) => void;
}) {
  const selected = choices.find(c => c.id === value);
  return <Expander title={title} open={open} onToggle={onToggle} footerWhenCollapsed
    footer={selected && <div className="pick-chosen">
      <Icon name="check-box" /><span className="pick-chosen-name">{selected.label}</span>
      <span className="pick-chosen-src">Internal</span>
    </div>}>
    <ul className="pick-list" aria-label={title + " options"}>
      {choices.map(c => <li key={c.id} className={`pick-row ${c.id === value ? "selected" : ""}`}>
        <button type="button" className="pick-main" aria-label={c.label} aria-pressed={c.id === value} onClick={() => onPick(c.id)}>
          <span className="pick-name">{c.label}</span><span className="pick-src"><span className="pick-src-name">Internal</span></span>
        </button>
      </li>)}
    </ul>
  </Expander>;
}

export function AbilitySplitPicker({ options, chosenId, onChoose }: { options: Option[]; chosenId?: string | null; onChoose: (id: string) => void }) {
  const combos = abilityCombinations(options).filter(c => !c.option.disabledReason);
  const shapes = [...new Map(combos.map(c => [c.amounts.join(","), c.amounts])).entries()];
  const initial = combos.find(c => c.option.id === chosenId);
  const [shape, setShape] = useState(initial?.amounts.join(",") ?? "");
  const [picks, setPicks] = useState<AbilityKey[]>(initial?.picks ?? []);
  // -1 is the distribution, nonnegative indices are individual ability choices, null is all collapsed.
  const [opened, setOpened] = useState<number | null>(initial ? null : -1);
  const amounts = shapes.find(([key]) => key === shape)?.[1] ?? [];
  // Equal increases are interchangeable. Require different abilities, but allow any order for equal amounts.
  const matches = (c: Combination, values: AbilityKey[]) => values.every((key, i) => c.picks.some((k,j) => key === k && c.amounts[j] === amounts[i]));
  const pool = combos.filter(c => c.amounts.join(",") === shape);
  const toggle = (index: number, open: boolean) => setOpened(open ? index : null);
  if (!shapes.length) return <p className="pick-empty">No eligible ability score improvements.</p>;
  return <div className="asi-split">
    <AbilityStep title="Ability score improvement" choices={shapes.map(([key, values]) => ({ id: key, label: distributionLabel(values) }))}
      value={shape} open={opened === -1} onToggle={open => toggle(-1, open)}
      onPick={key => { if (key !== shape) { setShape(key); setPicks([]); setOpened(0); } else setOpened(picks.length < amounts.length ? picks.length : null); }} />
    {amounts.length > 0 && <div className="asi-steps">
      {amounts.map((amount, i) => {
        if (i > picks.length) return null;
        const choices = ABILITY_KEYS.filter(k => !picks.slice(0,i).includes(k) && pool.some(c => matches(c,[...picks.slice(0,i),k])))
          .map(k => ({ id: k, label: `${ABILITY_LABEL[k]} +${amount}` }));
        const repeated = amounts.filter(a => a === amount).length > 1;
        return <AbilityStep key={i} title={`Ability score +${amount}${repeated ? ` (${i + 1})` : ""}`} choices={choices}
          value={picks[i]} open={opened === i} onToggle={open => toggle(i, open)} onPick={id => {
            const prefix = [...picks.slice(0,i), id as AbilityKey];
            const retained = [...prefix, ...picks.slice(i + 1)];
            const next = new Set(retained).size === retained.length && pool.some(c => matches(c,retained)) ? retained : prefix;
            setPicks(next);
            const complete = next.length === amounts.length ? pool.find(c => matches(c,next)) : undefined;
            if (complete) {
              setOpened(null);
              if (complete.option.id !== chosenId) onChoose(complete.option.id);
            } else {
              setOpened(next.length);
            }
          }} />;
      })}
    </div>}
  </div>;
}
