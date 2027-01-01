import { fireEvent, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it } from "vitest";
import { RollProvider, useRoller } from "./RollContext";
import { setDieForTests, useRolls } from "./rollStore";
import { rollTableResult, validateRollTable } from "../../../lib/rollTable";

describe("roll table in play", () => {
  afterEach(() => setDieForTests(null));
  it("shows the rolled outcome in the result card and session history", () => {
    setDieForTests(() => 5);
    const rows = [{min: 1,max: 3,result:"Quiet"}, {min: 4,max: 6,result:"Bright"}];
    function Table() {
      const roller = useRoller();
      const history = useRolls("character-table");
      const { expr } = validateRollTable("1d6", rows);
      return <><button onClick={() => roller.dice({label:"Random effect",expr:expr!,outcome:n=>rollTableResult(rows,n)})}>Roll table</button>
        <output data-testid="history">{JSON.stringify(history)}</output></>;
    }
    render(<RollProvider characterId="character-table"><Table /></RollProvider>);
    fireEvent.click(screen.getByText("Roll table"));
    expect(screen.getByTestId("roll-result").textContent).toContain("Bright");
    expect(JSON.parse(screen.getByTestId("history").textContent!)[0]).toMatchObject({total:5,breakdown:expect.stringContaining("Bright")});
  });
});
