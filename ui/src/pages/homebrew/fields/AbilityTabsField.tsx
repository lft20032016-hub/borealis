import type { AbilityTabDefinition, PsionicMetadata } from "../../../api/types/character";
import { PsionicControlsField } from "./PsionicControlsField";
import { PsionicsTrackingField } from "./PsionicsTrackingField";

const object = (value: unknown): Record<string, unknown> =>
  value && typeof value === "object" && !Array.isArray(value) ? value as Record<string, unknown> : {};

type Props = { id: string; value: unknown; onChange: (value: unknown) => void };

/** Configure independent content-defined catalogs and their optional resources. */
export function AbilityTabsField({ id, value, onChange }: Props) {
  const tabs: AbilityTabDefinition[] = Array.isArray(value) ? value : [];
  const update = (i: number, patch: Partial<AbilityTabDefinition>) =>
    onChange(tabs.map((tab, n) => n === i ? { ...tab, ...patch } : tab));
  const add = () => {
    let n = 1;
    while (tabs.some((tab) => tab.id === `tab-${n}`)) n++;
    onChange([...tabs, { id: `tab-${n}`, label: "New ability tab" }]);
  };
  return <div id={id} className="hb-psionic-controls">
    {tabs.map((tab, i) => <fieldset key={i} className="hb-psionic-control">
      <legend>Ability tab {i + 1}</legend>
      <label>Tab ID<input value={tab.id} onChange={e => update(i, { id: e.target.value })} /></label>
      <label>Display label<input value={tab.label} onChange={e => update(i, { label: e.target.value })} /></label>
      <label>Resource ID (optional)<input value={tab.resource_id ?? ""} onChange={e => update(i, { resource_id: e.target.value || undefined })} /></label>
      <PsionicsTrackingField id={`${id}-tracking-${i}`} generic value={tab}
        onChange={v => update(i, { resource_tracking: v.resource_tracking as AbilityTabDefinition["resource_tracking"] })} />
      <fieldset><legend>Maximum ability order by level (optional)</legend>
        {(tab.order_progression ?? []).map((row, n) => <div key={n} className="hb-psionic-control-values">
          <label>Level<input type="number" min={1} max={20} value={row.class_level}
            onChange={e => update(i, { order_progression: tab.order_progression?.map((r, k) => k === n ? { ...r, class_level: Number(e.target.value) } : r) })} /></label>
          <label>Maximum order<input type="number" min={0} max={999} value={row.maximum_order}
            onChange={e => update(i, { order_progression: tab.order_progression?.map((r, k) => k === n ? { ...r, maximum_order: Number(e.target.value) } : r) })} /></label>
          <button type="button" className="btn btn-sm" onClick={() => update(i, { order_progression: (tab.order_progression?.length ?? 0) > 1 ? tab.order_progression?.filter((_, k) => k !== n) : undefined })}>Remove</button>
        </div>)}
        <button type="button" className="btn btn-sm" onClick={() => update(i, { order_progression: [...(tab.order_progression ?? []), { class_level: 1, maximum_order: 1 }] })}>Add order limit</button>
      </fieldset>
      <button type="button" className="btn btn-sm" onClick={() => onChange(tabs.filter((_, n) => n !== i))}>Remove tab</button>
    </fieldset>)}
    <button type="button" className="btn btn-sm" onClick={add}>Add ability tab</button>
  </div>;
}

/** Edit an individual custom ability. Descriptive effects still use the shared description field. */
export function AbilityDefinitionField({ id, value, onChange }: Props) {
  const ability = object(value) as PsionicMetadata;
  const update = (patch: Partial<PsionicMetadata>) => onChange({ ...ability, ...patch });
  const augments = ability.augmentations ?? [];
  return <div id={id} className="hb-psionic-controls">
    <label>Tab ID<input value={ability.tab ?? ""} onChange={e => update({ tab: e.target.value })} /></label>
    <label>Category<input value={ability.category ?? ""} onChange={e => update({ category: e.target.value || undefined })} /></label>
    <label>Order (optional)<input type="number" min={1} max={999} value={ability.order ?? ""} onChange={e => update({ order: e.target.value ? Number(e.target.value) : undefined })} /></label>
    <label><input type="checkbox" checked={ability.at_will ?? false} onChange={e => update({ at_will: e.target.checked })} /> At will</label>
    {(["time", "range", "duration", "target"] as const).map(key => <label key={key}>{key === "time" ? "Activation" : key}
      <input value={ability.activation?.[key] ?? ""} onChange={e => update({ activation: { ...ability.activation, [key]: e.target.value } })} /></label>)}
    <label><input type="checkbox" checked={ability.activation?.concentration ?? false} onChange={e => update({ activation: { ...ability.activation, concentration: e.target.checked } })} /> Concentration</label>
    <label>Reference existing spell ID (optional)<input value={ability.spell_reference?.id ?? ""} onChange={e => update({ spell_reference: e.target.value ? { ...ability.spell_reference, id: e.target.value } : undefined })} /></label>
    <PsionicControlsField id={`${id}-controls`} value={ability.play_controls} onChange={play_controls => update({ play_controls })} />
    <fieldset><legend>Augmentations</legend>
      {augments.map((a, i) => <div key={a.id} className="hb-psionic-control">
        <label>Name<input value={a.name} onChange={e => update({ augmentations: augments.map((r, n) => n === i ? { ...r, name: e.target.value } : r) })} /></label>
        <label>Description<textarea value={a.description} onChange={e => update({ augmentations: augments.map((r, n) => n === i ? { ...r, description: e.target.value } : r) })} /></label>
        <label>Resource ID<input value={a.resource ?? ""} onChange={e => update({ augmentations: augments.map((r, n) => n === i ? { ...r, resource: e.target.value || undefined } : r) })} /></label>
        <label>Cost<input type="number" min={0} value={a.cost ?? 0} onChange={e => update({ augmentations: augments.map((r, n) => n === i ? { ...r, cost: Number(e.target.value) } : r) })} /></label>
        <button type="button" className="btn btn-sm" onClick={() => update({ augmentations: augments.filter((_, n) => i !== n) })}>Remove augmentation</button>
      </div>)}
      <button type="button" className="btn btn-sm" onClick={() => {
        let n = 1; while (augments.some(a => a.id === `augment-${n}`)) n++;
        update({ augmentations: [...augments, { id: `augment-${n}`, name: "New augmentation", description: "" }] });
      }}>Add augmentation</button>
    </fieldset>
  </div>;
}
