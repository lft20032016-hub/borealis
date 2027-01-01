import { fireEvent, render, screen } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";
import { PsionicsTrackingField } from "./PsionicsTrackingField";

describe("PsionicsTrackingField", () => {
  it("allows a scaling die to progress to d20 without losing the stored row", () => {
    const onChange = vi.fn();
    render(<PsionicsTrackingField id="scaling" value={{
      resource_tracking: {
        mode: "scaling_dice",
        scaling_dice: { progression: [{ level: 1, value: "d12" }, { level: 20, value: "d20" }] },
      },
    }} onChange={onChange} />);
    const dice = screen.getAllByLabelText("Die");
    expect((dice[1] as HTMLSelectElement).value).toBe("d20");
    fireEvent.change(dice[0]!, { target: { value: "d20" } });
    expect(onChange).toHaveBeenCalledWith(expect.objectContaining({
      resource_tracking: expect.objectContaining({
        scaling_dice: expect.objectContaining({ progression: [{ level: 1, value: "d20" }, { level: 20, value: "d20" }] }),
      }),
    }));
  });
  it("preserves sibling class Psionics metadata when tracking settings change", () => {
    const onChange = vi.fn();
    const orderProgression = [{ class_level: 1, maximum_order: 2 }];
    render(
      <PsionicsTrackingField
        id="psionics-tracking"
        value={{ resource_tracking: { mode: "none" }, order_progression: orderProgression }}
        onChange={onChange}
      />,
    );

    fireEvent.change(screen.getByLabelText("Tracking mode"), {
      target: { value: "points_with_limit" },
    });

    expect(onChange).toHaveBeenCalledWith(
      expect.objectContaining({
        resource_tracking: expect.objectContaining({ mode: "points_with_limit" }),
        order_progression: orderProgression,
      }),
    );
  });
});
