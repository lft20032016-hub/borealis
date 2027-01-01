import { useState } from "react";
import { fireEvent, render, screen } from "@testing-library/react";
import { describe, expect, it } from "vitest";
import { PsionicControlsField } from "./PsionicControlsField";
import type { PsionicPlayControl } from "../../../api/types/character";

describe("ability roll table creator", () => {
  it("authors multiple inclusive outcome rows and flags gaps", () => {
    function Editor() {
      const [rows, setRows] = useState<PsionicPlayControl[]>([]);
      return <><PsionicControlsField id="controls" value={rows} onChange={setRows} /><output data-testid="saved">{JSON.stringify(rows)}</output></>;
    }
    render(<Editor />);
    fireEvent.click(screen.getByText("Add control"));
    fireEvent.change(screen.getByLabelText("Control type"), { target: { value: "roll_table" } });
    fireEvent.change(screen.getByLabelText("To"), { target: { value: 3 } });
    expect(screen.getByText(/without gaps or overlaps/)).toBeTruthy();
    fireEvent.click(screen.getByText("Add result"));
    fireEvent.change(screen.getAllByLabelText("To")[1]!, { target: { value: 6 } });
    fireEvent.change(screen.getAllByLabelText("Result")[1]!, { target: { value: "A second outcome" } });
    const saved = JSON.parse(screen.getByTestId("saved").textContent!);
    expect(saved[0]).toMatchObject({ kind: "roll_table", expression: "1d6", rows: [
      { min: 1, max: 3, result: "Outcome" }, { min: 4, max: 6, result: "A second outcome" },
    ] });
    expect(screen.queryByText(/without gaps or overlaps/)).toBeNull();
  });
});
