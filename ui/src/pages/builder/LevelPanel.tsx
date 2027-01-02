import { useEffect, useState } from "react";
import { useNavigate } from "react-router";
import { useShell } from "../../components/shell/ShellContext";
import type { ElementSummary } from "../../api/contract";
import { Button, Expander, MetroProgressBar, PrereqUnmetMark, ScoreInput, TextBox, useConfirm } from "../../components";
import { haptic } from "../../lib/haptics";
import { usePhone } from "../../lib/phone";
import { useApi } from "../../state/ApiContext";
import { useCharacter } from "../../state/CharacterContext";
import { useSettings } from "../../state/SettingsContext";
import { FA5_LEVEL_DOWN_ALT, FA5_LEVEL_UP_ALT } from "../../components/controls/openIcons";
import { PaneShell } from "./DescriptionPane";
import { useClassLevelMoves } from "./LevelSplit";
import { MulticlassExpander } from "./MulticlassList";

/** Font Awesome Free 5 level-up-alt / level-down-alt (CC BY 4.0, see components/controls/openIcons.ts). */
function BarArrow({ dir }: { dir: "up" | "down" }) {
  const g = dir === "up" ? FA5_LEVEL_UP_ALT : FA5_LEVEL_DOWN_ALT;
  return <svg className="icon" viewBox={g.viewBox} style={dir === "up" ? { width: 7, height: 11, marginLeft: 5, marginRight: 0 } : { width: 7, height: 11, marginLeft: 2, marginRight: 2 }} aria-hidden="true" focusable="false"><path d={g.d} /></svg>;
}

function XpField({ xp, onCommit }: { xp: number; onCommit: (v: number) => void }) {
  const [v, setV] = useState(String(xp));
  useEffect(() => setV(String(xp)), [xp]);
  return (
    <label className="lvl-xp"><span>Experience points</span>
      <TextBox type="number" inputMode="numeric" min={0} value={v} onChange={(e) => setV(e.target.value)}
        onBlur={() => { const n = Number(v); if (Number.isFinite(n) && n >= 0 && n !== xp) onCommit(n); }}
        onKeyDown={(e) => e.key === "Enter" && e.currentTarget.blur()} />
    </label>
  );
}

interface HpLevelRollProps {
  classLabel: string;
  level: number;
  value: number;
  isAverage: boolean;
  hitDie: number;
  /** A roll, or null to use the average. */
  onSet: (value: number | null) => void;
}

/** One class level's hit die value: a stepper (stepping enters a roll) and an Avg toggle (pressed = the level uses the average). */
function HpLevelRoll({ classLabel, level, value, isAverage, hitDie, onSet }: HpLevelRollProps) {
  const label = `${classLabel} level ${level} HP roll`;
  return (
    <>
      <ScoreInput label={label} value={value} min={1} max={hitDie} format={(n) => (isAverage ? `${n} (avg)` : String(n))} onChange={onSet} />
      <button type="button" className="lvl-link lvl-avg" aria-pressed={isAverage} aria-label={`Avg hit points for ${classLabel} level ${level}`}
        title={isAverage ? "Uses the average. Press to keep it as a roll." : "Use the average"}
        onClick={() => onSet(isAverage ? value : null)}>Avg</button>
    </>
  );
}

export function LevelsPane() {
  return (
    <PaneShell title="Level up and HP" imageIcon={false} intro="Gain a level in your current class, or start a new one."
      readText="Level up. Gain a level in your current class, or start a new one. Hit points: each level adds a hit die roll or the average, plus your Constitution modifier.">
      <h3 className="desc-h">Leveling up</h3>
      <p className="desc-line">Experience points only prompt you: a level is never added automatically. Press Level up on a class block when you are ready, then make the new choices that appear on the other Build tabs.</p>
      <h3 className="desc-h">Hit points</h3>
      <p className="desc-line">Your first level uses the largest value of the hit die. Later levels use the average. When the average setting is off, each level can use the average or a roll you enter here: step the value to enter a roll, or press Avg to go back to the average. Constitution adds to every level.</p>
      <h3 className="desc-h">Multiclassing</h3>
      <p className="desc-line">A new class needs the listed ability scores. Each class keeps its own level, hit die and features.</p>
      <h3 className="desc-h">Dividing your levels</h3>
      <p className="desc-line">Move levels gives some of your main class's levels to another class without changing your level: a level 9 Fighter can become a Fighter 5 / Wizard 4. Move levels on a class card changes the split, and Remove gives that class's levels back to your main class. Choices made at the moved levels are dropped, and the moved levels ask for their own.</p>
    </PaneShell>
  );
}

/** Short class descriptions for the class cards (compendium class entries, by id). */
function useClassBlurbs(ruleset: string): Record<string, string> {
  const api = useApi();
  const [blurbs, setBlurbs] = useState<Record<string, string>>({});
  useEffect(() => {
    let live = true;
    void api.searchCompendium({ query: { query: "", types: ["class"], ruleset: ruleset as ElementSummary["rulesets"][number], limit: 100, offset: 0 } })
      .then((p) => { if (live) setBlurbs(Object.fromEntries(p.items.map((c) => [c.id, c.shortDescription]))); })
      .catch(() => undefined);
    return () => { live = false; };
  }, [api, ruleset]);
  return blurbs;
}

/** Classic builder "LEVEL UP & MULTICLASSING" content: XP bar, level line with grey remove-level, a card per class and the multiclass expander anchored to the bottom. The flyout has no XP input (experience lives in Manage); the page variant keeps it. */
export function LevelPanel({ embedded = false }: { embedded?: boolean }) {
  const { snapshot, mutate } = useCharacter();
  const { settings } = useSettings();
  const confirm = useConfirm();
  const nav = useNavigate();
  const { setLevelUpOpen } = useShell();
  const blurbs = useClassBlurbs(snapshot?.ruleset ?? "dnd2024");
  const phone = usePhone();
  const moves = useClassLevelMoves(snapshot);
  if (!snapshot) return null;
  const lv = snapshot.level;
  const extended = !!snapshot.options.custom["ID_BOREALIS_OPTION_EXTENDED_LEVELING"];
  const expanded = extended && lv.total >= 20;
  const removeLevel = async () => {
    if (settings.confirmRemoveLevel) {
      const r = await confirm({ title: lv.total > 20 ? "Remove expanded level" : "Remove last level", body: `Reduce your character from level ${lv.total} to ${lv.total - 1}? The most recent level and its selections will be dropped, including its paired gestalt level if present.`, confirmLabel: "Remove level", danger: true });
      if (r !== "confirm") return;
    }
    await mutate((api, id) => api.levelDown({ characterId: id }));
  };
  const reduceGestalt = async (slotId: string, name: string | null, levels: number) => {
    if (settings.confirmRemoveLevel) {
      const r = await confirm({ title: levels === 0 ? "Remove gestalt class" : "Remove gestalt level", body: `Remove parallel levels from ${name ?? "the empty class"}? Primary character level and XP stay unchanged.`, confirmLabel: "Remove", danger: true });
      if (r !== "confirm") return;
    }
    await mutate((api, id) => api.setClassLevels({ characterId: id, classSlotId: slotId, levels }));
  };
  const toClassTab = () => { setLevelUpOpen(false); nav("/builder/class"); };
  const gestalt = snapshot.options.custom["ID_BOREALIS_OPTION_GESTALT_LEVELING"];
  const gestaltLevel = lv.classes.filter(c => c.slotId.startsWith("gestalt-")).reduce((n, c) => n + c.level, 0);
  const canGestalt = gestalt && gestaltLevel < lv.total && !lv.classes.some(c => (c.isMain || c.slotId.startsWith("gestalt-")) && !c.name);
  const mainLevel = lv.classes.find((c) => c.isMain)?.level ?? 0;
  const span = lv.nextLevelXp !== null ? lv.nextLevelXp - lv.currentLevelXp : 1;
  return (
    <div className="lvl">
      {!embedded && <h2 className="lvl-title">Level up &amp; multiclassing</h2>}
      <div className="lvl-xpbar">
        <span>{lv.currentLevelXp} XP</span>
        <MetroProgressBar label="Progress to next level" value={lv.nextLevelXp !== null ? lv.xp - lv.currentLevelXp : 1} max={span} />
        <span>{lv.nextLevelXp !== null ? `${lv.nextLevelXp} XP` : lv.canLevelUp ? "Milestone" : "MAX"}</span>
      </div>
      <p className="lvl-status">
        <span>Your character is level {lv.total}</span>
        <i className="lvl-dot" aria-hidden="true" />
        <button type="button" className="lvl-link remove" disabled={!lv.canLevelDown} onClick={() => void removeLevel()}><BarArrow dir="down" /> {lv.total > 20 ? "Remove expanded level" : "Remove the last level"}</button>
      </p>
      {!embedded && <XpField xp={lv.xp} onCommit={(xp) => void mutate((api, id) => api.setXp({ characterId: id, xp }))} />}
      {lv.levelUpAvailable && <p className="lvl-note" role="status"><strong>Level up available.</strong> Your experience has reached the next threshold.</p>}
      {lv.classes.map((c) => (
        <section key={c.slotId} className="lvl-class" aria-label={c.name ? `${c.name} ${c.level}` : `Empty ${c.level}`}>
          <header>
            <h3>{c.name ? `${c.name} (${c.level})${c.slotId.startsWith("gestalt-") ? " · Parallel track" : gestalt ? " · Primary track" : ""}` : `${phone ? "Empty" : "EMPTY"} (${c.level})`}{c.prerequisitesUnmet && <> <PrereqUnmetMark /></>}</h3>
            <button type="button" className="lvl-link up" aria-label={`Level up ${c.name ?? "class"}`} disabled={(c.slotId.startsWith("gestalt-") ? !canGestalt : !lv.canLevelUp || expanded) || c.level >= 20 || (!c.name && !c.isMain)}
              onClick={() => { haptic("levelUp"); void mutate((api, id) => api.levelUp({ characterId: id, classSlotId: c.slotId })); }}>Level up <BarArrow dir="up" /></button>
          </header>
          <p className="lvl-sub">{c.name ? ((c.classId && blurbs[c.classId]) || `d${c.hitDie} hit die${c.subclass ? ` - ${c.subclass.name}` : ""}`) : c.slotId.startsWith("gestalt-") ? "Choose a class for the parallel track in Build → Class." : "Select a multiclass from the Multiclass (Level N) selection picker."}</p>
          {!c.isMain && !c.slotId.startsWith("gestalt-") && (
            <div className="lvl-class-actions">
              <button type="button" className="lvl-link move" aria-label={`Move levels to or from ${c.name ?? "the empty multiclass"}`} disabled={mainLevel + c.level < 3}
                title="Move levels between this class and your main class. Your level stays the same." onClick={() => moves.moveLevels(c)}>Move levels</button>
              <button type="button" className="lvl-link drop" aria-label={`Remove multiclass ${c.name ?? "(empty)"}`}
                disabled={mainLevel + c.level > 20}
                title={mainLevel + c.level > 20 ? "The main class cannot exceed 20. Use Remove expanded level instead." : "Give this class's levels back to your main class"} onClick={() => void moves.removeMulticlass(c)}>{expanded ? "Remove multiclass" : "Remove"}</button>
            </div>
          )}
          {c.slotId.startsWith("gestalt-") && <div className="lvl-class-actions">
            <button type="button" className="lvl-link drop" onClick={() => void reduceGestalt(c.slotId, c.name, c.level - 1)}>Remove gestalt level</button>
            {c.level > 1 && <button type="button" className="lvl-link drop" onClick={() => void reduceGestalt(c.slotId, c.name, 0)}>Remove gestalt class</button>}
          </div>}
          {c.name && !snapshot.options.averageHp && (
            <div className="hp-rolls" aria-label={`Hit point rolls (d${c.hitDie})`}>
              {c.hpRolls.map((r, i) => (
                <div key={i} className="lvl-roll">
                  <span className="small muted">Lv {i + 1}</span>
                  {c.isMain && i === 0 ? <strong>{r} (max)</strong> : (
                    <HpLevelRoll classLabel={c.name ?? "Class"} level={i + 1} value={r} isAverage={c.hpAverage[i] ?? false} hitDie={c.hitDie}
                      onSet={(value) => void mutate((api, id) => api.setHpRoll({ characterId: id, classSlotId: c.slotId, level: i + 1, value }))} />
                  )}
                </div>
              ))}
            </div>
          )}
        </section>
      ))}
      {gestalt && <section className="lvl-class"><h3>Parallel track: {gestaltLevel} / {lv.total}</h3><p className="lvl-sub">Each character level pairs one primary level with one parallel level. Use the higher hit die for each pair. Complete the parallel track before leveling the primary track again.</p><button type="button" className="lvl-link up" disabled={!canGestalt || (gestaltLevel > 0 && !snapshot.options.multiclassing)} onClick={() => { void mutate((api, id) => api.levelUp({ characterId: id, classSlotId: "gestalt-new" })).then(next => { if (next) toClassTab(); }); }}>{gestaltLevel === 0 ? "Choose parallel class" : "Multiclass on parallel track"}</button></section>}
      {extended && <div className="lvl-multi">
        <Expander flyout key={expanded ? "expanded" : "standard"} title="Expanded leveling" defaultOpen={expanded}>
          <p className="lvl-multi-text">Advance beyond level 20, up to character level 50. Each class is capped at level 20. Expanded levels retain your previous class features and proficiency bonus.</p>
          {!expanded && <p className="lvl-multi-text blocked">Reach character level 20 to take an expanded level.</p>}
          {expanded && <>
            <p className="lvl-multi-text">Expanded levels: {lv.total - 20} / 30</p>
            {lv.classes.filter(c => !c.slotId.startsWith("gestalt-") && c.name && c.level < 20).map(c => <div className="lvl-mc-row" key={c.slotId}>
              <div><h4>{c.name} ({c.level})</h4></div>
              <div className="lvl-mc-actions"><Button disabled={!lv.canLevelUp || lv.classes.some(s => !s.slotId.startsWith("gestalt-") && !s.name)} aria-label={`Take expanded level in ${c.name}`}
                onClick={() => { haptic("levelUp"); void mutate((api, id) => api.levelUp({ characterId: id, classSlotId: c.slotId })); }}>Take expanded level</Button></div>
            </div>)}
            <div className="lvl-mc-row">
              <div><h4>New class</h4><p className="lvl-prereq">Choose an eligible class in Build → Class</p></div>
              <div className="lvl-mc-actions"><Button disabled={!lv.canLevelUp || !lv.canMulticlass || lv.classes.some(s => !s.slotId.startsWith("gestalt-") && !s.name)}
                onClick={() => { haptic("levelUp"); void mutate((api, id) => api.addMulticlass({ characterId: id })).then(next => { if (next) toClassTab(); }); }}>Take expanded level (new class)</Button></div>
            </div>
            {lv.multiclassBlockedReason && <p className="lvl-multi-text blocked">{lv.multiclassBlockedReason}</p>}
            {lv.classes.some(s => !s.slotId.startsWith("gestalt-") && !s.name) && <p className="lvl-multi-text blocked">Choose the pending class before taking another expanded level.</p>}
            <div className="lvl-mc-row">
              <div><h4>Remove expanded level</h4><p className="lvl-multi-text">Return to level {Math.max(20, lv.total - 1)}. Does not transfer levels between classes.</p></div>
              <div className="lvl-mc-actions"><Button aria-label="Remove most recent expanded level" disabled={lv.total <= 20 || !lv.canLevelDown} onClick={() => void removeLevel()}>Remove expanded level</Button></div>
            </div>
          </>}
        </Expander>
      </div>}
      <MulticlassExpander snapshot={snapshot} expandedLeveling={expanded} onAdded={toClassTab} onSplit={(row) => moves.splitInto(row, toClassTab)} />
      {moves.dialog}
    </div>
  );
}
