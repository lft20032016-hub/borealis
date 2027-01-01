import type { CharacterSnapshot, PsionicMetadata, RegisteredElementSnapshot, SelectionSlot } from "../../api/contract";
import type { AbilityTabDefinition } from "../../api/types/character";

const CATEGORY: Record<string, string> = {
  power: "Power", talent: "Talent", discipline: "Discipline", mode: "Mode", psionic_spell: "Psionic spell", other: "Other",
};

/** UI keys have a namespace so content cannot shadow built-in sections. */
export const tabKey = (id: string) => id === "psionics" ? id : `ability:${id}`;

export function tabsOf(entry: RegisteredElementSnapshot): AbilityTabDefinition[] {
  if (entry.abilityTabs?.length) return entry.abilityTabs;
  return entry.givesPsionics ? [{ id: "psionics", label: "Psionics", resource_id: `psionics:${entry.element.id}`,
    resource_tracking: entry.psionics?.resource_tracking, order_progression: entry.psionics?.order_progression }] : [];
}

export function activeAbilityTabs(s: CharacterSnapshot): AbilityTabDefinition[] {
  const result = new Map<string, AbilityTabDefinition>();
  for (const entry of s.elements ?? []) for (const tab of tabsOf(entry)) {
    if (!result.has(tab.id)) result.set(tab.id, tab);
  }
  return [...result.values()];
}

export const slotAbilityTab = (slot: SelectionSlot) => slot.abilityTab ?? (slot.tab === "psionics" ? "psionics" : undefined);

/** Acquired abilities, scoped to the catalog; normalize legacy metadata at the boundary. */
export function psionicAbilities(elements: RegisteredElementSnapshot[] | undefined, tabId = "psionics"): RegisteredElementSnapshot[] {
  const byId = new Map((elements ?? []).filter((e) =>
    (e.abilityTab ?? (e.element.type === "psionic-ability" ? "psionics" : undefined)) === tabId)
    .map((e) => [e.element.id, { ...e, psionics: e.ability ?? e.psionics }]));
  return [...byId.values()].sort((a, b) => a.element.name.localeCompare(b.element.name));
}

/** Category, tier and at-will text. */
export const psionicText = (p: PsionicMetadata | null | undefined): string =>
  [p?.category && (CATEGORY[p.category] ?? p.category), p?.order ? `Order ${p.order}` : null, p?.at_will ? "At will" : null].filter(Boolean).join(" · ");
