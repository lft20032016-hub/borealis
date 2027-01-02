import { describe, expect, it } from "vitest";
import type { PlayState, SpellEntry } from "../api/contract";
import { castChoices, choiceLabel, defaultChoice } from "../pages/play/cast";

// GitHub #14: which slot a tap on Cast spends. The spell's own level when a slot of it is left, Pact Magic when that is
// the only way, otherwise the menu asks; a higher slot is never spent without a choice.

const spell = (level: number, ritual = false): SpellEntry => ({
  id: "s", name: "Spell", level, school: "Evocation", prepared: true, alwaysPrepared: false, origin: "class", slotId: null, canReplace: false,
  concentration: false, ritual, casting: null, sourceName: "", ready: true,
});
const play = (slots: [number, number, number][], pact: [number, number, number] | null = null) => ({
  spellSlots: slots.map(([level, max, used]) => ({ level, max, used })),
  pactSlots: pact ? { level: pact[0], max: pact[1], used: pact[2] } : null,
}) as unknown as PlayState;

describe("cast choices", () => {
  it("offers every pool at or above the spell's level that has a slot left, then the ritual", () => {
    const choices = castChoices(spell(1, true), play([[1, 4, 4], [2, 3, 1], [3, 2, 0]], [2, 2, 1]));
    expect(choices.map(choiceLabel)).toEqual([
      "Level 2 slot (2 left)", "Level 3 slot (2 left)", "Pact Magic slot, level 2 (1 left)", "As a ritual (no slot)",
    ]);
  });

  it("a tap spends a slot of the spell's own level, ordinary before Pact Magic", () => {
    const p = play([[1, 4, 0], [2, 3, 0]], [1, 1, 0]);
    expect(defaultChoice(spell(1), castChoices(spell(1), p))).toEqual({ kind: "slot", level: 1, pact: false, left: 4 });
    const pactOnly = play([[1, 4, 4]], [1, 1, 0]);
    expect(defaultChoice(spell(1), castChoices(spell(1), pactOnly))).toEqual({ kind: "slot", level: 1, pact: true, left: 1 });
  });

  it("a warlock's only way is the pact slot, at its level", () => {
    const p = play([], [3, 2, 0]);
    expect(defaultChoice(spell(1), castChoices(spell(1), p))).toEqual({ kind: "slot", level: 3, pact: true, left: 2 });
  });

  it("asks when the own level is spent and several higher slots or a ritual remain", () => {
    expect(defaultChoice(spell(1), castChoices(spell(1), play([[1, 2, 2], [2, 3, 0], [3, 1, 0]])))).toBeNull();
    expect(defaultChoice(spell(1, true), castChoices(spell(1, true), play([[1, 2, 2]])))).toBeNull();
    expect(castChoices(spell(1), play([[1, 2, 2]]))).toEqual([]);
  });

  it("a spell its feature casts without a slot offers that first and a tap spends nothing (2024 Pact of the Chain)", () => {
    const familiar = { ...spell(1, true), name: "Find Familiar", noSlot: true };
    const p = play([], [1, 1, 0]);
    const choices = castChoices(familiar, p);
    expect(choices.map(choiceLabel)).toEqual(["Without a slot", "Pact Magic slot, level 1 (1 left)", "As a ritual (no slot)"]);
    expect(defaultChoice(familiar, choices)).toEqual({ kind: "free" });
    // with every slot spent it can still be cast
    expect(castChoices(familiar, play([], [1, 1, 1])).map(choiceLabel)).toEqual(["Without a slot", "As a ritual (no slot)"]);
  });
});

// GitHub #117: a species' lineage spell is cast once per Long Rest without a slot (its free cast, a resource pool), or
// with a slot when the feature allows it.
describe("free casts", () => {
  const pool = "free_cast:SYN_TRAIT:s";
  const withFreeCast = (left: number, alsoWithSlots: boolean, slots: [number, number, number][] = []) => ({
    ...play(slots),
    freeCasts: [{ spell: "s", name: "Spell", uses: 1, usesRule: "1", recharge: "long_rest", alsoWithSlots, source: "SYN_TRAIT" }],
    resources: [{ id: pool, name: "Spell (free cast)", max: 1, current: left, source: "Synth Trait", recharge: ["long_rest"], shortRestRegain: null, longRestRegainAll: true }],
  }) as unknown as PlayState;

  it("offers the free cast first and a tap spends it, then the slots", () => {
    const p = withFreeCast(1, true, [[1, 2, 0]]);
    const choices = castChoices(spell(1), p);
    expect(choices.map(choiceLabel)).toEqual(["Free cast (1 left)", "Level 1 slot (2 left)"]);
    expect(defaultChoice(spell(1), choices)).toEqual({ kind: "freeCast", poolId: pool, left: 1 });
  });

  it("a spent free cast leaves the slots", () => {
    expect(castChoices(spell(1), withFreeCast(0, true, [[1, 2, 0]])).map(choiceLabel)).toEqual(["Level 1 slot (2 left)"]);
  });

  it("an Other Spells spell takes slots only when its free cast allows them, and never a ritual", () => {
    const ritual = spell(1, true);
    expect(castChoices(ritual, withFreeCast(1, false, [[1, 2, 0]]), true).map(choiceLabel)).toEqual(["Free cast (1 left)"]);
    expect(castChoices(ritual, withFreeCast(0, false, [[1, 2, 0]]), true)).toEqual([]);
    expect(castChoices(ritual, withFreeCast(0, true, [[1, 2, 0]]), true).map(choiceLabel)).toEqual(["Level 1 slot (2 left)"]);
  });
});

describe("custom spell tracker casting", () => {
  it("offers every configured casting level and tracker with its own cost", () => {
    const p = {
      ...play([]),
      trackers: [
        { id: "tracker-1", name: "Psi Points", max: 20, used: 3, reset: "long_rest", countsUp: false, spellCosts: { "1": 1, "3": 3, "5": 5 } },
        { id: "tracker-2", name: "Mana", max: 30, used: 2, reset: "long_rest", countsUp: false, spellCosts: { "1": 2, "5": 12 } },
      ],
    } as unknown as PlayState;
    const choices = castChoices(spell(1), p);
    expect(choices.filter((c) => c.kind === "customTracker").map(choiceLabel)).toEqual([
      "Cast with Psi Points (cost 1, level 1)",
      "Cast with Psi Points (cost 3, level 3)",
      "Cast with Psi Points (cost 5, level 5)",
      "Cast with Mana (cost 2, level 1)",
      "Cast with Mana (cost 12, level 5)",
    ]);
    expect(defaultChoice(spell(1), choices)).toBeNull();
    expect(choices.find((c) => c.kind === "customTracker" && c.trackerId === "tracker-2" && c.castLevel === 5))
      .toMatchObject({ kind: "customTracker", cost: 12, castLevel: 5 });
  });

  it("does not offer counting-up trackers or costs the character cannot afford", () => {
    const p = {
      ...play([]),
      trackers: [
        { id: "tracker-1", name: "Doom", max: 20, used: 0, reset: "never", countsUp: true, spellCosts: { "1": 1 } },
        { id: "tracker-2", name: "Mana", max: 4, used: 3, reset: "never", countsUp: false, spellCosts: { "1": 2 } },
      ],
    } as unknown as PlayState;
    expect(castChoices(spell(1), p)).toEqual([]);
  });
});


describe("content-defined resource casting", () => {
  it("offers only configured spell levels that the active pool can pay", () => {
    const s = {...spell(2), resourcePayments: [
      {resourceId: "focus", castLevel: 1, cost: 1},
      {resourceId: "focus", castLevel: 2, cost: 3},
      {resourceId: "focus", castLevel: 3, cost: 5},
      {resourceId: "missing", castLevel: 2, cost: 1},
    ]};
    const p = {...play([]), resources: [{id:"focus", name:"Focus", current:6, max:8, maxPerActivation:4}]} as unknown as PlayState;
    expect(castChoices(s, p, true).map(choiceLabel)).toEqual(["Cast with Focus (cost 3, level 2)"]);
    expect(castChoices(spell(2), p)).toEqual([]);
  });
});

describe("instance-owned spellcasting charges", () => {
  it("offers separate casting choices and drops only the exhausted item", () => {
    const first = "item-resource:item-1:charges";
    const second = "item-resource:item-2:charges";
    const s = {...spell(2), resourcePayments: [
      {resourceId:first,castLevel:3,cost:2},
      {resourceId:second,castLevel:3,cost:2},
    ]};
    const p = {...play([]),resources:[
      {id:first,name:"Charges (item-1)",current:4,max:4},
      {id:second,name:"Charges (item-2)",current:4,max:4},
    ]} as unknown as PlayState;
    expect(castChoices(s,p,true).map(choiceLabel)).toEqual([
      "Cast with Charges (item-1) (cost 2, level 3)",
      "Cast with Charges (item-2) (cost 2, level 3)",
    ]);
    p.resources[0]!.current = 1;
    expect(castChoices(s,p,true).map(choiceLabel)).toEqual(["Cast with Charges (item-2) (cost 2, level 3)"]);
  });
});
