import { useState } from "react";
import type { HomebrewRef } from "../../../api/contract";
import { ReferencePicker } from "../pickers/ReferencePicker";

type Weapon = { damage?: string; damage_type?: string; versatile?: string; range?: string; finesse?: boolean; light?: boolean; two_handed?: boolean; enhancement?: number };
type Stage = { weapon?: Weapon; armor_bonus?: number; id: string; name: string; description?: string; threshold?: number; grants?: string[]; rules?: unknown[] };
type Track = { id: string; name: string; advancement?: "manual" | "character_level" | "class_level"; class?: string; cumulative?: boolean; stages: Stage[] };
type Props = { id: string; value: unknown; onChange: (tracks: Track[]) => void };

function nextId(prefix: string, list: { id: string }[]) {
  let n = 1;
  while (list.some(row => row.id === `${prefix}-${n}`)) n++;
  return `${prefix}-${n}`;
}

/** The stage names are display text; IDs remain stable after author renames. */
export function ProgressionsField({ id, value, onChange }: Props) {
  const tracks = Array.isArray(value) ? value as Track[] : [];
  const [picking, setPicking] = useState<{ track: number; stage: number } | null>(null);
  const update = (i: number, patch: Partial<Track>) => onChange(tracks.map((track, n) => i === n ? { ...track, ...patch } : track));
  const editStage = (i: number, j: number, patch: Partial<Stage>) => update(i, { stages: tracks[i]!.stages.map((stage, n) => j === n ? { ...stage, ...patch } : stage) });
  const pick = (refs: HomebrewRef[]) => {
    if (!picking) return;
    const { track, stage } = picking;
    const current = tracks[track]?.stages[stage];
    if (current) editStage(track, stage, { grants: [...new Set([...(current.grants ?? []), ...refs.map(r => r.id)])] });
    setPicking(null);
  };
  return <div id={id} className="hb-psionic-controls">
    {tracks.map((track, i) => <fieldset key={track.id}>
      <legend>{track.name || "Progression"}</legend>
      <label>Name<input value={track.name} onChange={e => update(i, { name: e.target.value })} /></label>
      <label>Advancement<select value={track.advancement ?? "manual"} onChange={e => update(i, { advancement: e.target.value as Track["advancement"], stages: track.stages.map((s, n) => ({ ...s, threshold: s.threshold ?? n + 1 })) })}>
        <option value="manual">Manual / milestones</option><option value="character_level">Character level</option><option value="class_level">Class level</option>
      </select></label>
      {track.advancement === "class_level" && <label>Class name<input value={track.class ?? ""} onChange={e => update(i, { class: e.target.value })} /></label>}
      <label><input type="checkbox" checked={track.cumulative !== false} onChange={e => update(i, { cumulative: e.target.checked })} /> Keep earlier stage rewards</label>
      {track.stages.map((stage, j) => <fieldset key={stage.id}>
        <legend>Stage {j + 1}</legend>
        <label>Stage name<input value={stage.name} onChange={e => editStage(i, j, { name: e.target.value })} /></label>
        {track.advancement && track.advancement !== "manual" && <label>Minimum level<input type="number" min={1} max={50} value={stage.threshold ?? j + 1} onChange={e => editStage(i, j, { threshold: Number(e.target.value) })} /></label>}
        <label>Description<textarea value={stage.description ?? ""} onChange={e => editStage(i, j, { description: e.target.value })} /></label>
        <details><summary>Weapon attack overrides (items only)</summary>
          {(["damage", "damage_type", "versatile", "range"] as const).map(key => <label key={key}>{({damage: "Damage dice", damage_type: "Damage type", versatile: "Versatile dice", range: "Range"})[key]}<input value={stage.weapon?.[key] ?? ""} placeholder="Inherit" onChange={e => editStage(i, j, { weapon: { ...stage.weapon, [key]: e.target.value || undefined } })} /></label>)}
          {(["finesse", "light", "two_handed"] as const).map(key => <label key={key}>{({finesse:"Finesse",light:"Light",two_handed:"Two-handed"})[key]}<select value={String(stage.weapon?.[key] ?? "")} onChange={e => editStage(i, j, { weapon: { ...stage.weapon, [key]: e.target.value === "" ? undefined : e.target.value === "true" } })}><option value="">Inherit</option><option value="true">Yes</option><option value="false">No</option></select></label>)}
          <label>Weapon enhancement<input type="number" min={-30} max={30} placeholder="Inherit" value={stage.weapon?.enhancement ?? ""} onChange={e => editStage(i,j,{ weapon:{...stage.weapon,enhancement:e.target.value === "" ? undefined : Number(e.target.value)} })}/></label>
        </details>
        <label>Item AC bonus<input type="number" min={-30} max={30} placeholder="Inherit" value={stage.armor_bonus ?? ""} onChange={e => editStage(i,j,{armor_bonus:e.target.value === "" ? undefined : Number(e.target.value)})}/></label>
        <p>Granted content</p>
        {(stage.grants ?? []).map(grant => <div key={grant} className="hb-psionic-control"><span>{grant}</span><button type="button" className="btn btn-sm" onClick={() => editStage(i, j, { grants: stage.grants?.filter(g => g !== grant) })}>Remove</button></div>)}
        <button type="button" className="btn btn-sm" onClick={() => setPicking({ track: i, stage: j })}>Add granted feature or content</button>
        <button type="button" className="btn btn-sm" disabled={track.stages.length <= 1} onClick={() => update(i, { stages: track.stages.filter((_, n) => n !== j) })}>Remove stage</button>
      </fieldset>)}
      <button type="button" className="btn btn-sm" onClick={() => update(i, { stages: [...track.stages, { id: nextId("stage", track.stages), name: `Stage ${track.stages.length + 1}`, threshold: (track.stages.at(-1)?.threshold ?? track.stages.length) + 1, grants: [] }] })}>Add stage</button>
      <button type="button" className="btn btn-sm" onClick={() => onChange(tracks.filter((_, n) => n !== i))}>Remove progression</button>
    </fieldset>)}
    <button type="button" className="btn btn-sm" onClick={() => onChange([...tracks, { id: nextId("progression", tracks), name: "New progression", advancement: "manual", cumulative: true, stages: [{ id: "stage-1", name: "Stage 1", threshold: 1, grants: [] }] }])}>Add progression</button>
    {picking && <ReferencePicker title="Grant content at this stage" target={{ types: ["Class Feature", "Archetype Feature", "Feat Feature", "Feat", "Grants", "Spell", "Proficiency", "Language", "Custom Ability"], multiple: true }} chosen={[]} onChoose={pick} onClose={() => setPicking(null)} />}
  </div>;
}
