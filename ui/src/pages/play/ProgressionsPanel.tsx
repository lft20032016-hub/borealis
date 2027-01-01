import type { CharacterSnapshot, SelectionSlot } from "../../api/contract";
import { Expander } from "../../components";
import { useApi } from "../../state/ApiContext";
import { useAsync } from "../../state/useAsync";
import { useCharacter } from "../../state/CharacterContext";
import { fetchAllSlotOptions } from "../builder/usePickerRows";
import { usePlayMutate } from "./playQueue";

export const progressionSlots = (s: CharacterSnapshot) => s.slots.filter(slot => slot.elementType === "progression-stage");
export const activeStages = (s: CharacterSnapshot) => s.elements.filter(entry => entry.element.type === "progression-stage");
export const hasProgressions = (s: CharacterSnapshot) => progressionSlots(s).length > 0 || activeStages(s).length > 0;

function StagePicker({ s, slot }: { s: CharacterSnapshot; slot: SelectionSlot }) {
  const api = useApi();
  const { revision, busy } = useCharacter();
  const mutate = usePlayMutate();
  const options = useAsync(() => fetchAllSlotOptions(api, {characterId: s.id, slotId: slot.id, query: ""}), [api, s.id, slot.id, revision]);
  const instance = slot.id.split("@")[1];
  const item = s.inventory.items.find(it => it.id === instance);
  const title = item ? `${slot.title} — ${item.name} (${item.id})` : slot.title;
  return <Expander title={title}>
    <p className="v5-note">Current stage: {slot.chosen?.name ?? "None selected"}</p>
    {options.error && <p role="alert">{options.error}</p>}
    <label className="v5-row static">
      <span>Stage</span>
      <select aria-label={title + " stage"} value={slot.chosen?.id ?? ""} disabled={busy || slot.locked || options.loading || !options.data} onChange={e => {
        const elementId = e.target.value;
        if (elementId) void mutate((api, characterId) => api.applySelection({ characterId, slotId: slot.id, elementId }));
      }}>
        <option value="" disabled>Select stage</option>
        {options.data?.items.flatMap(o => o.versions ?? [o]).map(o => <option key={o.id} value={o.id} disabled={!!o.disabledReason}>{o.name}</option>)}
      </select>
    </label>
    {slot.chosen && <p className="v5-note">{s.play.features.find(f => f.id === slot.chosen?.id)?.description.replace(/<[^>]*>/g,"")}</p>}
  </Expander>;
}

export function ProgressionsPanel({ s }: { s: CharacterSnapshot }) {
  return <div className="pr-cols pr-one">
    {progressionSlots(s).map(slot => <StagePicker key={slot.id} s={s} slot={slot} />)}
    {activeStages(s).filter(entry => entry.acquired !== "selected").map(entry => {
      const parent = s.elements.find(e => e.index === entry.parent);
      return <Expander key={entry.index} title={parent?.element.name ?? "Automatic progression"}>
        <p>Current stage: <strong>{entry.element.name}</strong></p>
        <p className="v5-note">Updates automatically as the character progresses.</p>
        <p>{s.play.features.find(f => f.id === entry.element.id)?.description.replace(/<[^>]*>/g,"")}</p>
      </Expander>;
    })}
  </div>;
}
