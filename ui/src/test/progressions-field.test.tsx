import { useState } from "react";
import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it } from "vitest";
import { ProgressionsField } from "../pages/homebrew/fields/ProgressionsField";

function Harness() {
  const [value, setValue] = useState<unknown>([]);
  return <><ProgressionsField id="progressions" value={value} onChange={setValue} /><output data-testid="saved">{JSON.stringify(value)}</output></>;
}

describe("Universal progression creator", () => {
  it("creates stages, changes advancement, and retains stable IDs on renaming", async () => {
    const user = userEvent.setup();
    render(<Harness />);
    await user.click(screen.getByRole("button", { name: "Add progression" }));
    await user.click(screen.getByRole("button", { name: "Add stage" }));
    await user.selectOptions(screen.getByLabelText("Advancement"), "character_level");
    await user.clear(screen.getAllByLabelText("Stage name")[1]!);
    await user.type(screen.getAllByLabelText("Stage name")[1]!, "Awakened");
    await user.click(screen.getByLabelText("Keep earlier stage rewards"));
    const data = JSON.parse(screen.getByTestId("saved").textContent!);
    expect(data[0]).toMatchObject({
      id: "progression-1", advancement: "character_level", cumulative: false,
      stages: [{ id: "stage-1", threshold: 1 }, { id: "stage-2", threshold: 2, name: "Awakened" }],
    });
  });
});
