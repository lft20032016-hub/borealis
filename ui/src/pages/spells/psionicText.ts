import type { PsionicMetadata, RegisteredElementSnapshot } from "../../api/contract";

const CATEGORY: Record<NonNullable<PsionicMetadata["category"]>, string> = {
  power: "Power", talent: "Talent", discipline: "Discipline", mode: "Mode", psionic_spell: "Psionic spell", other: "Other",
};

/** The acquired Psionic Abilities, one per element, by name. */
export function psionicAbilities(elements: RegisteredElementSnapshot[] | undefined): RegisteredElementSnapshot[] {
  const byId = new Map((elements ?? []).filter((e) => e.element.type === "psionic-ability").map((e) => [e.element.id, e]));
  return [...byId.values()].sort((a, b) => a.element.name.localeCompare(b.element.name));
}

/** "Power · Order 1", as a spell's "Cantrip · Illusion". Empty for an ability without metadata. */
export const psionicText = (p: PsionicMetadata | null | undefined): string =>
  [p?.category && CATEGORY[p.category], p?.order ? `Order ${p.order}` : null, p?.at_will ? "At will" : null].filter(Boolean).join(" · ");
