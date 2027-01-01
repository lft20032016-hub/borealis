import type { CharacterSnapshot, RegisteredElementSnapshot } from "../../api/contract";
import type { PsionicPlayControl } from "../../api/types/character";
import { Button, EmptyState } from "../../components";
import { Expander } from "../../components/controls";
import { useCharacter } from "../../state/CharacterContext";
import { Tag } from "../ai/Panes";
import { psionicAbilities, psionicText, tabsOf } from "../spells/psionicText";
import { ElementDescription } from "./PlaySplit";
import { usePlayMutate } from "./playQueue";
import { rollTableResult, validateRollTable } from "../../lib/rollTable";
import { tryParseNotation } from "../../lib/dice";
import { useRoller } from "./rolls/RollContext";

const progressionValue = (rows: { level: number; value: number }[] | undefined, level: number): number =>
  [...(rows ?? [])].filter((row) => row.level <= level).sort((a, b) => b.level - a.level)[0]?.value ?? 0;

type ClassPsionicPool = {
  resourceId: string;
  name: string;
  max: number | null;
  current: number | null;
  limit: number;
  die: string | null;
  poolEnabled: boolean;
};

const classResourceOf = (s: CharacterSnapshot, tabId: string): ClassPsionicPool[] => {
  const pools = new Map<string, ClassPsionicPool>();
  for (const entry of s.elements ?? []) for (const tab of tabsOf(entry)) {
    if (tab.id !== tabId) continue;
    const level = entry.managerLevel ?? s.level.classes.find((c) => c.classId === entry.element.id)?.level ?? s.level.total;
    const tracking = tab.resource_tracking;
    const resourceId = tab.resource_id || `ability:${entry.element.id}:${tab.id}`;
    const resource = s.play.resources.find((r) => r.id === resourceId);
    if (tracking?.mode === "points_with_limit" && tracking.points && resource) {
      pools.set(resourceId, { resourceId, name: resource.name, max: resource.max, current: resource.current,
        limit: resource.maxPerActivation ?? progressionValue(tracking.points.spend_limit, level), die: null, poolEnabled: true });
    }
    if (tracking?.mode === "scaling_dice" && tracking.scaling_dice) {
      const scaling = tracking.scaling_dice;
      const die = [...scaling.progression].filter((row) => row.level <= level).sort((a, b) => b.level - a.level)[0]?.value;
      if (!die || (scaling.pool_enabled && !resource)) continue;
      pools.set(resourceId, { resourceId, name: resource?.name ?? scaling.name ?? tab.label, max: resource?.max ?? null,
        current: resource?.current ?? null, limit: scaling.pool_enabled ? (resource?.maxPerActivation ?? 1) : 0,
        die, poolEnabled: scaling.pool_enabled });
    }
  }
  return [...pools.values()];
};

/** An ability's base cost, joined to the character's pool it is paid from (undefined pool: not on this character). */
function costOf(s: CharacterSnapshot, entry: RegisteredElementSnapshot) {
  const cost = s.play.resourceCosts.find((c) => c.option === entry.element.name);
  return cost ? { cost, pool: s.play.resources.find((r) => r.id === cost.resource) } : null;
}

function useSpend() {
  const run = usePlayMutate();
  return (resourceId: string, uses: number) => void run((api, characterId) => api.spendResource({ characterId, resourceId, uses }));
}

function useClassPsionicSpend() {
  const run = usePlayMutate();
  return (resourceId: string, uses: number) => run((api, characterId) => api.spendResource({ characterId, resourceId, uses }));
}

function useClassPsionicRestore() {
  const run = usePlayMutate();
  return (resourceId: string, uses: number) => run((api, characterId) => api.restoreResource({ characterId, resourceId, uses }));
}

const groupName = (e: RegisteredElementSnapshot): string =>
  e.psionics?.at_will ? "At will" : e.psionics?.order ? `Order ${e.psionics.order}` : "Abilities";
const groupRank = (e: RegisteredElementSnapshot): number => (e.psionics?.at_will ? 0 : e.psionics?.order ?? 10);

/** Play > Psionics, laid out as Play > Spells: the pool, then the abilities by Order with a Spend button on each. */
export function PsionicsPanel({ s, selectedId, onSelect, tabId = "psionics", label = "Psionics" }: { s: CharacterSnapshot; selectedId: string | null; onSelect: (id: string) => void; tabId?: string; label?: string }) {
  const { busy } = useCharacter();
  const spend = useSpend();
  const spendClassPool = useClassPsionicSpend();
  const restoreClassPool = useClassPsionicRestore();
  const roller = useRoller();
  const classPools = classResourceOf(s, tabId);
  const abilities = psionicAbilities(s.elements, tabId).sort((a, b) => groupRank(a) - groupRank(b));
  const groups = [...new Set(abilities.map(groupName))];
  const pools = [...new Map(abilities.flatMap((e) => {
    const ids = [costOf(s, e)?.cost.resource, ...(e.psionics?.augmentations ?? []).map((a) => a.resource)];
    return s.play.resources.filter((r) => ids.includes(r.id)).map((r) => [r.id, r] as const);
  })).values()];
  return (
    <Expander title={label} headerExtra={<span>{abilities.length}</span>}>
      {classPools.length > 0 && (
        <ul className="v5-list" aria-label={`${label} trackers`}>
          {classPools.map((pool) => {
            const current = pool.current;
            const spendMax = current === null ? 0 : Math.min(current, pool.limit);
            const dieExpr = pool.die ? tryParseNotation(pool.die) : null;
            const rollDie = () => {
              if (!dieExpr) return;
              if (pool.poolEnabled) {
                void spendClassPool(pool.resourceId, pool.limit).then((result) => {
                  if (result) roller.dice({ label: pool.name, expr: dieExpr });
                });
              } else {
                roller.dice({ label: pool.name, expr: dieExpr });
              }
            };
            return <li key={pool.resourceId} className="v5-line pr-line">
              <span className="v5-row static grow">
                <span className="grow">{pool.name}
                  {pool.poolEnabled && <span className="v5-note" style={{ display: "block" }}>Up to {pool.limit} per activation</span>}
                </span>
                {current !== null && <span className="meta">{current}/{pool.max}</span>}
              </span>
              {pool.die && <span className="v5-ctrls pr-rolls"><Button small disabled={!dieExpr || (pool.poolEnabled && (busy || current === null || current < pool.limit || pool.limit < 1))} onClick={rollDie}>{pool.poolEnabled ? `Spend ${pool.limit} & Roll` : `Roll ${pool.die}`}</Button></span>}
              {pool.poolEnabled && !pool.die && <span className="v5-ctrls pr-rolls">
                <Button small disabled={busy || current === null || current < 1 || pool.limit < 1} onClick={() => spendClassPool(pool.resourceId, 1)}>Spend 1</Button>
                {spendMax > 1 && <Button small disabled={busy} onClick={() => spendClassPool(pool.resourceId, spendMax)}>Spend {spendMax}</Button>}
              </span>}
              {pool.poolEnabled && <span className="v5-ctrls pr-rolls">
                <Button small disabled={busy || current === null || current >= (pool.max ?? 0)} onClick={() => restoreClassPool(pool.resourceId, 1)}>Restore 1</Button>
              </span>}
            </li>;
          })}
        </ul>
      )}
      {pools.length > 0 && (
        <ul className="v5-list" aria-label={`${label} resources`}>
          {pools.map((r) => (
            <li key={r.id} className="v5-line pr-line">
              <span className="v5-row static grow"><span className="grow">{r.name}</span><span className="meta">{r.current}/{r.max}</span></span>
            </li>
          ))}
        </ul>
      )}
      {abilities.length === 0 && <EmptyState title="No abilities yet">Choose abilities on Magic.</EmptyState>}
      {groups.map((group) => (
        <div key={group}>
          <div className="v5-group pr-level">{group}</div>
          <ul className="v5-list" aria-label={`${label} ${group.toLowerCase()}`}>
            {abilities.filter((e) => groupName(e) === group).map((e) => {
              const selected = e.element.id === selectedId;
              const paid = costOf(s, e);
              return (
                <li key={e.element.id} className={`v5-line pr-line ${selected ? "is-selected" : ""}`}>
                  <button type="button" className="v5-row grow pr-name" aria-current={selected} aria-label={`${e.element.name}, description`} onClick={() => onSelect(e.element.id)}>
                    <span className="grow">{e.element.name}</span>
                    {e.psionics?.activation?.concentration && <Tag title="Concentration">C</Tag>}
                    <span className="meta">{e.psionics?.activation?.time ?? ""}</span>
                  </button>
                  {paid?.pool && paid.cost.cost > 0 && (
                    <span className="v5-ctrls pr-rolls">
                      <Button small disabled={busy || paid.pool.current < paid.cost.cost || (paid.pool.maxPerActivation !== undefined && paid.cost.cost > paid.pool.maxPerActivation)} aria-label={`Spend ${paid.cost.cost} ${paid.pool.name} on ${e.element.name}`}
                        onClick={() => spend(paid.cost.resource, paid.cost.cost)}>Spend {paid.cost.cost}</Button>
                    </span>
                  )}
                </li>
              );
            })}
          </ul>
        </div>
      ))}
    </Expander>
  );
}

function PsionicPlayControls({ s, entry }: { s: CharacterSnapshot; entry: RegisteredElementSnapshot }) {
  const run = usePlayMutate();
  const roller = useRoller();
  const controls = entry.psionics?.play_controls ?? [];
  const saved = s.play.psionicControls?.[entry.element.id] ?? {};
  if (controls.length === 0) return null;
  const save = (control: PsionicPlayControl, value: number | boolean) =>
    void run((api, characterId) => api.setPsionicControlState({ characterId, abilityId: entry.element.id, controlId: control.id, value }));
  return (
    <section className="pr-psionic-controls" aria-label="Ability controls">
      <h2>Controls</h2>
      <ul className="v5-list">
        {controls.map((control) => {
          const current = saved[control.id];
          if (control.kind === "dice") {
            const expr = tryParseNotation(control.expression);
            return <li key={control.id} className="v5-line pr-line">
              <span className="v5-row static grow"><span className="grow"><strong>{control.label}</strong>{control.description && <span className="v5-note" style={{ display: "block" }}>{control.description}</span>}</span></span>
              <span className="v5-ctrls pr-rolls"><Button small disabled={!expr} onClick={() => expr && roller.dice({ label: control.label, expr })}>Roll {control.expression}</Button></span>
            </li>;
          }
          if (control.kind === "roll_table") {
            const { expr, error } = validateRollTable(control.expression, control.rows);
            return <li key={control.id} className="v5-line pr-line">
              <span className="v5-row static grow"><span className="grow"><strong>{control.label}</strong>
                {control.description && <span className="v5-note" style={{ display: "block" }}>{control.description}</span>}
                {error && <span className="v5-note" style={{ display: "block" }} role="status">{error}</span>}
                {!error && <details><summary>Possible results</summary><ul>{control.rows.map((row, i) =>
                  <li key={i}>{row.min === row.max ? row.min : `${row.min}–${row.max}`}: {row.result}</li>)}</ul></details>}
              </span></span>
              <span className="v5-ctrls pr-rolls"><Button small disabled={!expr}
                onClick={() => expr && roller.dice({ label: control.label, expr, outcome: total => rollTableResult(control.rows, total) })}>Roll {control.expression}</Button></span>
            </li>;
          }
          if (control.kind === "tracker") {
            const value = typeof current === "number" ? current : control.initial ?? 0;
            const max = control.maximum;
            return <li key={control.id} className="v5-line pr-line">
              <span className="v5-row static grow"><span className="grow"><strong>{control.label}</strong>{control.description && <span className="v5-note" style={{ display: "block" }}>{control.description}</span>}</span></span>
              <span className="v5-count" role="status">{max === undefined ? value : `${value}/${max}`}</span>
              <span className="v5-ctrls pr-rolls">
                <Button small disabled={value <= -9999} aria-label={`Decrease ${control.label}`} onClick={() => save(control, value - 1)}>−</Button>
                <Button small disabled={value >= 9999 || (max !== undefined && value >= max)} aria-label={`Increase ${control.label}`} onClick={() => save(control, value + 1)}>+</Button>
              </span>
            </li>;
          }
          const checked = typeof current === "boolean" ? current : control.default_checked ?? false;
          return <li key={control.id} className="v5-line pr-line">
            <label className="v5-row grow"><span className="grow"><strong>{control.label}</strong>{control.description && <span className="v5-note" style={{ display: "block" }}>{control.description}</span>}</span>
              <input type="checkbox" checked={checked} onChange={(e) => save(control, e.target.checked)} />
            </label>
          </li>;
        })}
      </ul>
    </section>
  );
}
/** Description pane body for a psionic ability: as a spell's, then its cost and augmentations. */
export function PsionicDetail({ s, psionicId, tabId = "psionics", label = "Psionics" }: { s: CharacterSnapshot; psionicId: string | null; tabId?: string; label?: string }) {
  const { busy } = useCharacter();
  const spend = useSpend();
  const entry = psionicAbilities(s.elements, tabId).find((e) => e.element.id === psionicId);
  if (!entry) return (<><h1 className="v5-desc-title">{label}</h1><p className="v5-lead">Select an ability to read its description.</p></>);
  const act = entry.psionics?.activation;
  const facts = [
    ["Activation", act?.time], ["Range", act?.range], ["Duration", act?.duration], ["Target", act?.target],
    ["Concentration", act?.concentration ? "Yes" : undefined],
  ].filter((f): f is [string, string] => !!f[1]);
  const paid = costOf(s, entry);
  const augments = entry.psionics?.augmentations ?? [];
  return (
    <ElementDescription elementId={entry.element.id}
      lead={<><h1 className="v5-desc-title">{entry.element.name}</h1><p className="v5-lead">{psionicText(entry.psionics) || entry.element.source}</p></>}>
      {facts.length > 0 && <ul className="pr-facts">{facts.map(([k, v]) => <li key={k}><i>{k}.</i> {v}</li>)}</ul>}
      {paid && <p className="v5-note">{paid.pool ? `Cost: ${paid.cost.cost} ${paid.pool.name} (${paid.pool.current}/${paid.pool.max} left)` : `Resource '${paid.cost.resource}' is not currently available.`}</p>}
      <PsionicPlayControls s={s} entry={entry} />
      {augments.length > 0 && (
        <section aria-label="Augmentations">
          <h2>Augmentations</h2>
          <ul className="v5-list">
            {augments.map((a) => {
              const pool = s.play.resources.find((r) => r.id === a.resource);
              const cost = a.cost ?? 0;
              return (
                <li key={a.id} className="v5-line pr-line">
                  <span className="v5-row static grow"><span className="grow"><strong>{a.name}</strong>
                    <span className="v5-note" style={{ display: "block" }}>{a.description}</span>
                    {a.resource && <span className="v5-note" style={{ display: "block" }}>{pool ? `${cost} ${pool.name} (${pool.current}/${pool.max} left)` : `Resource '${a.resource}' is not currently available.`}</span>}
                  </span></span>
                  {a.resource && cost > 0 && <span className="v5-ctrls pr-rolls">
                    <Button small disabled={busy || !pool || pool.current < cost || (pool.maxPerActivation !== undefined && cost > pool.maxPerActivation)} aria-label={`Spend ${cost} on ${a.name}`} onClick={() => spend(a.resource!, cost)}>Spend {cost}</Button>
                  </span>}
                </li>
              );
            })}
          </ul>
        </section>
      )}
    </ElementDescription>
  );
}
