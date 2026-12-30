import { fireEvent, render, screen } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";
import { PsionicsTrackingField } from "./PsionicsTrackingField";

describe("PsionicsTrackingField", () => {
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
