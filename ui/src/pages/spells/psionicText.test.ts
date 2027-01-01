import { describe, expect, it } from "vitest";
import type { CharacterSnapshot, RegisteredElementSnapshot } from "../../api/contract";
import { activeAbilityTabs, psionicAbilities, tabKey, tabsOf } from "./psionicText";

const element = (id: string, extra: Partial<RegisteredElementSnapshot> = {}): RegisteredElementSnapshot => ({
  element: { id, name: id, type: "psionic-ability", source: "Test" },
  givesPsionics: false, index: 0, parent: null, acquired: "granted", ...extra,
});

describe("content-defined ability tabs", () => {
  it("deduplicates grants by stable ID and isolates acquired abilities", () => {
    const elements = [
      element("provider", { abilityTabs: [{ id: "focus", label: "Focus" }, { id: "actions", label: "Techniques" }] }),
      element("extra", { abilityTabs: [{ id: "focus", label: "Other label" }] }),
      element("focus-one", { abilityTab: "focus", ability: { tab: "focus", category: "Technique" } }),
      element("action-one", { abilityTab: "actions", ability: { tab: "actions" } }),
    ];
    expect(activeAbilityTabs({ elements } as CharacterSnapshot).map(t => t.label)).toEqual(["Focus", "Techniques"]);
    expect(tabKey("actions")).not.toBe("actions");
    expect(psionicAbilities(elements, "focus").map(e => e.element.id)).toEqual(["focus-one"]);
    expect(psionicAbilities(elements, "actions").map(e => e.element.id)).toEqual(["action-one"]);
  });
  it("keeps the old Psionics tab and resource identity for legacy data", () => {
    const legacy = element("old-class", { givesPsionics: true });
    expect(tabsOf(legacy)[0]?.resource_id).toBe("psionics:old-class");
    expect(tabKey("psionics")).toBe("psionics");
  });
});
