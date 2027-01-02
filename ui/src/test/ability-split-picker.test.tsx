import { fireEvent, render, screen } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";
import { AbilitySplitPicker } from "../pages/builder/AbilitySplitPicker";

const options = [
  { id: "sd", name: "Strength +2, Dexterity +1" },
  { id: "sc", name: "Strength +2, Constitution +1" },
  { id: "ds", name: "Dexterity +2, Strength +1" },
  { id: "equal", name: "Wisdom +1, Charisma +1" },
  { id: "disabled", name: "Strength +2, Intelligence +1", disabledReason: "At maximum" },
];
const click = (name: string) => fireEvent.click(screen.getByRole("button", { name, exact: true }));

describe("compact ASI expanders", () => {
  it("narrows to valid individual ability choices and commits the existing engine ID", () => {
    const choose = vi.fn();
    render(<AbilitySplitPicker options={options} onChoose={choose} />);
    click("Ability Score Increase +2, +1");
    click("Strength +2");
    expect(screen.queryByRole("button", { name: "Strength +1" })).toBeNull();
    expect(screen.queryByRole("button", { name: "Intelligence +1" })).toBeNull();
    click("Constitution +1");
    click("Apply improvement");
    expect(choose).toHaveBeenCalledWith("sc");
  });
  it("restores a saved choice and lets the user change just the second increase", () => {
    const choose = vi.fn();
    render(<AbilitySplitPicker options={options} chosenId="sd" onChoose={choose} />);
    expect(screen.getByText("Strength +2")).toBeTruthy();
    expect(screen.getByText("Dexterity +1")).toBeTruthy();
    expect((screen.getByRole("button", { name: "Apply improvement" }) as HTMLButtonElement).disabled).toBe(true);
    click("Ability score +1");
    click("Constitution +1");
    click("Apply improvement");
    expect(choose).toHaveBeenCalledWith("sc");
  });
  it("allows equal increases in either order without selecting an ability twice", () => {
    const choose = vi.fn();
    render(<AbilitySplitPicker options={options} onChoose={choose} />);
    click("Ability Score Increase +1, +1");
    click("Charisma +1");
    expect(screen.queryByRole("button", { name: "Charisma +1" })).toBeNull();
    click("Wisdom +1");
    click("Apply improvement");
    expect(choose).toHaveBeenCalledWith("equal");
  });
});
