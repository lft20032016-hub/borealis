type CastingCosts = {resource_id: string; spellcasting?: string; spell_ids?: string[]; costs: Record<string, number>};

export function SpellResourceCastingField({ id, value, onChange }: {id: string; value: unknown; onChange: (value: unknown) => void}) {
  const entries: CastingCosts[] = Array.isArray(value) ? value : [];
  const patch = (index: number, change: Partial<CastingCosts>) => onChange(entries.map((e, i) => i === index ? {...e, ...change} : e));
  return <div id={id} className="hb-psionic-controls">
    {entries.map((entry, index) => <fieldset key={index} className="hb-psionic-control">
      <legend>Casting resource</legend>
      <label>Resource ID<input value={entry.resource_id} onChange={e => patch(index, {resource_id: e.target.value})} /></label>
      <label>Spellcasting block (optional)<input value={entry.spellcasting ?? ""} placeholder="Declaring class or item" onChange={e => patch(index, {spellcasting: e.target.value || undefined})} /></label>
      <label>Limit to spell IDs (optional, separated by commas)<input value={(entry.spell_ids ?? []).join(",")} onChange={e => patch(index, {spell_ids: e.target.value ? e.target.value.split(",") : undefined})} /></label>
      <fieldset><legend>Cost by casting level</legend>
        {Array.from({length: 9}, (_, i) => String(i + 1)).map(level => <label key={level}>Level {level}
          <input type="number" min={1} value={entry.costs?.[level] ?? ""} onChange={e => {
            const costs = {...entry.costs};
            const amount = Number(e.target.value);
            if (e.target.value && Number.isInteger(amount) && amount > 0) costs[level] = amount;
            else delete costs[level];
            patch(index, {costs});
          }} />
        </label>)}
      </fieldset>
      <button type="button" className="btn btn-sm" onClick={() => onChange(entries.filter((_, i) => i !== index))}>Remove casting resource</button>
    </fieldset>)}
    <button type="button" className="btn btn-sm" onClick={() => onChange([...entries, {resource_id: "", costs: {}}])}>Add casting resource</button>
  </div>;
}
