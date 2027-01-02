import { screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it } from "vitest";
import { MockApi } from "../api/mock";
import { renderApp, seededId } from "./utils";

describe("expanded leveling flyout", () => {
  it("removes an empty expanded class level rather than moving it back into a capped main class", async () => {
    const api = new MockApi({ aiChunkDelayMs: 2, rng: () => 0.5 });
    api.presetSettings({ confirmRemoveLevel: true });
    const id = await seededId(api, "Seraphine");
    let snap = await api.getSnapshot({ characterId: id });
    await expect(api.setCharacterOptions({ characterId: id, options: { custom: { ID_BOREALIS_OPTION_EXTENDED_LEVELING: true } } })).rejects.toBeTruthy();
    while (snap.level.total < 20) snap = await api.levelUp({ characterId: id, classSlotId: "c0" });
    await api.setCharacterOptions({ characterId: id, options: { custom: { ...snap.options.custom, ID_BOREALIS_OPTION_EXTENDED_LEVELING: true } } });
    await api.addMulticlass({ characterId: id });
    const user = userEvent.setup();
    renderApp("/sheet", { api, openCharacterId: id });
    await user.click(await screen.findByRole("button", { name: "Level Up" }));
    const dialog = await screen.findByRole("dialog", { name: "Level up & multiclassing" });
    expect(within(dialog).getByText("Expanded levels: 1 / 30")).toBeTruthy();
    expect(within(dialog).getByRole("button", { name: "Remove multiclass (empty)" })).toHaveProperty("disabled", true);
    await user.click(within(dialog).getByRole("button", { name: "Remove most recent expanded level" }));
    const confirm = await screen.findByRole("dialog", { name: "Remove expanded level" });
    await user.click(within(confirm).getByRole("button", { name: "Remove level" }));
    await waitFor(async () => {
      expect((await api.getSnapshot({ characterId: id })).level.total).toBe(20);
    });
    await waitFor(() => expect(within(dialog).getByRole("button", { name: "Take expanded level (new class)" })).toHaveProperty("disabled", false));
  });
});
