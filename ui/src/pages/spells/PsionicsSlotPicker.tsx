import type { SelectionSlot } from "../../api/contract";
import { Button } from "../../components";
import { PickerFilterBar } from "../builder/PickerFilterBar";
import { usePickerRows } from "../builder/usePickerRows";
import { useCharacter } from "../../state/CharacterContext";

/** A Psionic Ability selection slot, backed by Borealis's ordinary selection engine. */
export function PsionicsSlotPicker({ characterId, slot, picked, onPick }: {
  characterId: string;
  slot: SelectionSlot;
  picked: string | null;
  onPick: (id: string) => void;
}) {
  const picker = usePickerRows(characterId, slot, !slot.locked);
  const { mutate, busy } = useCharacter();

  const choose = (elementId: string) => {
    onPick(elementId);
    void mutate((api, id) => api.applySelection({ characterId: id, slotId: slot.id, elementId }));
  };

  return (
    <section className="sp-block" aria-label={slot.title}>
      <div className="sp-col">
        <div className="sp-main-wrap">
          <div className="ap-band">
            <h2>{slot.title}{slot.of > 1 ? ` (${slot.ordinal} of ${slot.of})` : ""}</h2>
            <span className="ap-stats">{slot.required ? "Required selection" : "Optional selection"}</span>
          </div>
          {slot.chosen && <p className="sp-empty">Selected: <strong>{slot.chosen.name}</strong></p>}
          {slot.chosen && !slot.required && !slot.locked && <Button small variant="ghost" disabled={busy}
            onClick={() => void mutate((api, id) => api.clearSelection({ characterId: id, slotId: slot.id }))}>Clear selection</Button>}
          {slot.hint && <p className="sp-empty">{slot.hint}</p>}
          {picker.showBar && <PickerFilterBar title="psionic abilities" filter={picker.filter} onChange={picker.setFilter}
            sources={picker.sources} editions={picker.editions} cleared={picker.cleared}
            shown={picker.visible.length} total={picker.rows.length} />}
          <div className="ap-scroll sp-main">
            <ul className="sp-known" aria-label={`${slot.title} eligible Psionic Abilities`}>
              {picker.options.error && <li role="alert">{picker.options.error}</li>}
              {!picker.options.error && picker.rows.length === 0 && <li>{picker.options.loading ? "Loading eligible abilities…" : "No eligible Psionic Abilities are available for this selection."}</li>}
              {picker.visible.map((row) => {
                const selected = slot.chosen?.id === row.shown.id;
                const disabled = !!row.shown.disabledReason || slot.locked || selected;
                return (
                  <li key={row.key} className={row.shown.id === picked ? "sel" : ""}>
                    <div>
                      <button type="button" className="ap-name" onClick={() => onPick(row.shown.id)}>{row.name}</button>
                      <span>{row.shown.sourceName}</span>
                      {row.shown.shortDescription && <p>{row.shown.shortDescription}</p>}
                      {row.shown.prerequisites && <small>Prerequisite: {row.shown.prerequisites}</small>}
                      {row.shown.disabledReason && <small>{row.shown.disabledReason}</small>}
                    </div>
                    {selected
                      ? <span className="sp-mark">Selected</span>
                      : <Button small variant="primary" disabled={busy || disabled} onClick={() => choose(row.shown.id)}>Choose</Button>}
                  </li>
                );
              })}
            </ul>
          </div>
        </div>
      </div>
    </section>
  );
}
