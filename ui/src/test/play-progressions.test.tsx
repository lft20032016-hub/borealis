import { screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, it, vi } from "vitest";
import { MockApi } from "../api/mock";
import type { CharacterSnapshot, SelectionSlot, SlotOption } from "../api/contract";
import { renderApp, seededId } from "./utils";

it("lets a player change an existing manual stage directly in Play", async () => {
  const api = new MockApi();
  const characterId = await seededId(api, "Seraphine");
  const snapshot = await api.getSnapshot({characterId});
  const first: SlotOption = {id:"stage-a",name:"Dormant",type:"progression-stage",source:"Test",sourceName:"Test",shortDescription:"",prerequisites:null,rulesets:[snapshot.ruleset]};
  const second: SlotOption = {...first,id:"stage-b",name:"Awakened"};
  const slot: SelectionSlot = { ...snapshot.slots[0]!, id:"ID_GROWTH:0:1", elementType:"progression-stage", title:"Growth", locked:false, chosen:first };
  let current: CharacterSnapshot = {...snapshot,slots:[...snapshot.slots,slot]};
  const snap = vi.spyOn(api,"loadCharacter").mockImplementation(async () => current);
  vi.spyOn(api,"getSlotOptions").mockResolvedValue({items:[first,second],total:2});
  const pick = vi.spyOn(api,"applySelection").mockImplementation(async ({elementId}) => {
    current = {...current,slots:current.slots.map(s => s.id === slot.id ? {...s,chosen:elementId === second.id ? second : first} : s)};
    return current;
  });
  renderApp("/play",{api,openCharacterId:characterId});
  const user = userEvent.setup();
  await user.click(await screen.findByRole("tab",{name:"Progressions"}));
  const select = await screen.findByRole("combobox",{name:"Growth stage"});
  await waitFor(() => expect((select as HTMLSelectElement).disabled).toBe(false));
  await user.selectOptions(select,second.id);
  await waitFor(() => expect(pick).toHaveBeenCalledWith({characterId,slotId:slot.id,elementId:second.id}));
  expect(await screen.findByText("Current stage: Awakened")).toBeTruthy();
  expect(snap).toHaveBeenCalled();
});
