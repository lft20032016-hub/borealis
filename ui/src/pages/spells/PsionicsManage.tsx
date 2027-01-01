import type { KeyboardEvent } from "react";
import type { ClassSpellcasting, SelectionSlot } from "../../api/contract";
import { Button } from "../../components";
import { RowDetail } from "../../components/RowDetail";
import { usePhone } from "../../lib/phone";
import type { ShownRow } from "../../lib/versions";
import { useCharacter } from "../../state/CharacterContext";
import { AddedPicks } from "../builder/AddedPicks";
import { PickerFilterBar } from "../builder/PickerFilterBar";
import { usePickerRows } from "../builder/usePickerRows";
import { Glyph } from "../equipment/Glyph";
import { psionicAbilities, psionicText, slotAbilityTab, tabsOf } from "./psionicText";
import { sourceOf } from "./SlotsTable";
import { Band } from "./TwoPane";
import "../equipment/equipment.css";

interface PickProps {
  picked: string | null;
  onPick: (id: string) => void;
}

const slotName = (s: SelectionSlot): string => (s.of > 1 ? `${s.title} (${s.ordinal} of ${s.of})` : s.title);

/** The highlighted slot's options as the spell grid lists spells: click describes, double-click or Enter chooses. */
function AbilityGrid({ characterId, slot, picked, onPick }: PickProps & { characterId: string; slot: SelectionSlot }) {
  const phone = usePhone();
  const picker = usePickerRows(characterId, slot, !slot.locked);
  const { mutate, busy } = useCharacter();
  const { options, rows, visible } = picker;
  const isChosen = (row: ShownRow) => slot.chosen?.id === row.shown.id;
  const blocked = (row: ShownRow) => busy || slot.locked || isChosen(row) || !!row.shown.disabledReason;
  const choose = (row: ShownRow) => {
    if (blocked(row)) return;
    onPick(row.shown.id);
    void mutate((api, id) => api.applySelection({ characterId: id, slotId: slot.id, elementId: row.shown.id }));
  };
  const onKey = (e: KeyboardEvent<HTMLButtonElement>, row: ShownRow) => {
    if (e.key !== "Enter") return;
    e.preventDefault();
    choose(row);
  };
  const described = visible.find((r) => r.shown.id === picked);
  return (
    <>
      {slot.hint && <p className="sp-info">{slot.hint}</p>}
      {picker.showBar && <PickerFilterBar title="abilities" filter={picker.filter} onChange={picker.setFilter}
        sources={picker.sources} editions={picker.editions} cleared={picker.cleared} shown={visible.length} total={rows.length} />}
      <div className="ap-scroll sp-main">
        <table className="ap-grid eq-grid sp-grid" aria-label={`${slot.title} eligible abilities`}>
          <thead>
            <tr>
              <th scope="col" className="sp-ck"><Glyph name="check" label="Chosen" /></th>
              <th scope="col" className="sp-name">Name</th>
              <th scope="col" className="sp-lvl">Prerequisite</th>
              <th scope="col" className="sp-src">Source</th>
            </tr>
          </thead>
          <tbody>
            {options.error && <tr className="ap-empty-row"><td colSpan={4} role="alert">{options.error}</td></tr>}
            {!options.error && visible.length === 0 && <tr className="ap-empty-row"><td colSpan={4}>
              {options.loading ? "Loading..." : rows.length === 0 ? "No eligible abilities for this selection." : "Nothing matches these filters."}
            </td></tr>}
            {visible.map((row) => {
              const o = row.shown;
              const need = o.disabledReason || o.prerequisites || "";
              return (
                <tr key={row.key} className={o.id === picked ? "sel" : ""} onMouseDown={() => onPick(o.id)} onDoubleClick={() => choose(row)}>
                  <td className="sp-ck">{isChosen(row) && <span className="sp-mark"><Glyph name="tick" label="Chosen" /></span>}</td>
                  <td className="sp-name">
                    <button type="button" className="ap-name" aria-disabled={!!o.disabledReason || undefined} title={o.disabledReason}
                      onClick={() => onPick(o.id)} onKeyDown={(e) => onKey(e, row)}>{row.name}</button>
                    <RowDetail parts={[need, o.sourceName]} />
                  </td>
                  <td className="sp-lvl">{need}</td>
                  <td className="sp-src">{o.sourceName}</td>
                </tr>
              );
            })}
          </tbody>
        </table>
      </div>
      {phone && described && !blocked(described) && (
        <div className="bp-choose"><Button variant="primary" className="bp-choose-btn" onClick={() => choose(described)}>Choose {described.name}</Button></div>
      )}
    </>
  );
}

/** Magic > Psionics: laid out as the Spellcasting tab (options, known list, DM extras, then the selection slots). */
export function PsionicsManage({ classes, picked, onPick, current, onCurrent, tabId = "psionics", label = "Psionics" }: PickProps & {
  tabId?: string; label?: string;
  classes: ClassSpellcasting[]; current: string | null; onCurrent: (slotId: string) => void;
}) {
  const { snapshot, mutate, busy } = useCharacter();
  if (!snapshot) return null;
  const slots = snapshot.slots.filter((s) => slotAbilityTab(s) === tabId);
  // a slot is always highlighted, so the grid has options to list: the clicked one, else the first open one
  const hot = slots.find((s) => s.id === current) ?? slots.find((s) => !s.chosen) ?? slots[0];
  const known = psionicAbilities(snapshot.elements, tabId);
  const stats: [string, string | number][] = (snapshot.elements ?? []).flatMap((entry) => {
    const level = entry.managerLevel ?? snapshot.level.classes.find((c) => c.classId === entry.element.id)?.level ?? snapshot.level.total;
    const row = (tabsOf(entry).find((tab) => tab.id === tabId)?.order_progression ?? []).filter((r) => r.class_level <= level).sort((a, b) => b.class_level - a.class_level)[0];
    return row ? [[`${entry.element.name} max order:`, row.maximum_order] as [string, number]] : [];
  });
  stats.push(["Chosen:", `${slots.filter((s) => s.chosen).length}/${slots.length}`], ["Known:", known.length]);

  return (
    <>
      <section className="sp-block" aria-label={`${label} management`}>
        <span className="sp-bar on" aria-hidden="true" />
        <div className="sp-col">
          <div className="sp-main-wrap">
            <Band title={label} stats={stats} />
            {hot
              ? <AbilityGrid key={hot.id} characterId={snapshot.id} slot={hot} picked={picked} onPick={onPick} />
              : <p className="sp-info">No ability selection slots are configured for this character.</p>}
          </div>
          <section className="sp-known" aria-label="Known abilities">
            <h3 className="sp-known-h">Known abilities</h3>
            <ul>
              {known.length === 0 && <li className="sp-known-empty">No known abilities yet.</li>}
              {known.map((e) => (
                <li key={e.element.id} className={picked === e.element.id ? "sel" : ""}>
                  <button type="button" onClick={() => onPick(e.element.id)}><b>{e.element.name}</b><span>{psionicText(e.psionics)}</span></button>
                </li>
              ))}
            </ul>
          </section>
          {tabId === "psionics" ? <AddedPicks kind="psionic" onDescribe={onPick} /> : <AddedPicks kind="custom_ability" abilityTab={tabId} onDescribe={onPick} />}
        </div>
      </section>
      {slots.length > 0 && (
        <section className="sp-slots-sec" aria-label={`${label} selection slots`}>
          <div className="ap-band">
            <h2>Selection slots</h2>
            <span className="ap-stats"><span>Available:<b>{slots.filter((s) => !s.chosen).length} / {slots.length}</b></span></span>
            {hot?.chosen && !hot.required && !hot.locked && (
              <Button small className="sp-replace" disabled={busy}
                onClick={() => void mutate((api, id) => api.clearSelection({ characterId: id, slotId: hot.id }))}>Clear selection</Button>
            )}
          </div>
          <div className="ap-scroll sp-slots-scroll">
            <table className="ap-grid eq-grid sp-grid" aria-label="Selection slots">
              <thead>
                <tr>
                  <th scope="col" className="sp-ck"><Glyph name="check" label="Chosen" /></th>
                  <th scope="col">Name</th><th scope="col">Selected ability</th><th scope="col" className="al-c">Gained on level</th>
                  <th scope="col" className="grow">Source</th>
                </tr>
              </thead>
              <tbody>
                {slots.map((s) => (
                  <tr key={s.id} aria-selected={s.id === hot?.id} className={s.id === hot?.id ? "sel" : ""} onClick={() => onCurrent(s.id)}>
                    <td className="sp-ck">{s.chosen && <span className="sp-mark"><Glyph name="tick" label="Chosen" /></span>}</td>
                    <td className="sp-slot-title"><button type="button" className="ap-name" onClick={() => onCurrent(s.id)}>{slotName(s)}</button>
                      <RowDetail parts={[`Gained on level ${s.gainedOnLevel}`, sourceOf(s, classes)]} /></td>
                    <td>{s.chosen ? <button type="button" className="ap-name" onClick={() => onPick(s.chosen!.id)}>{s.chosen.name}</button> : <span className="sp-open">not selected{s.required ? "" : " (optional)"}</span>}</td>
                    <td className="al-c">{s.gainedOnLevel}</td>
                    <td className="grow">{sourceOf(s, classes)}</td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        </section>
      )}
    </>
  );
}
