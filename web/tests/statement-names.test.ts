// @vitest-environment node
import { describe, expect, it } from "vitest";
import { monthBeside, statementMonth } from "../src/screens/cards/statement-names.ts";

const days = (closingDay: number, dueDay: number) => ({ closingDay, dueDay });

describe("the month a statement is named by", () => {
  it("is that of the normal due day, whatever a weekend moves", () => {
    // Due on 1 February, 1 March and 30 March.
    const closings = ["2027-01-23", "2027-02-23", "2027-03-23"];

    const named = closings.map((closing) => statementMonth(closing, days(23, 30)));

    expect(named).toEqual(["2027-01", "2027-02", "2027-03"]);
  });

  it("is February for a due day February does not have", () => {
    for (const due of [29, 30, 31]) {
      expect(statementMonth("2027-02-23", days(23, due)), String(due)).toBe("2027-02");
    }
  });

  it("is the month after the closing when the due day is not after the closing day", () => {
    expect(statementMonth("2026-12-23", days(23, 5))).toBe("2027-01");
    expect(statementMonth("2026-12-23", days(23, 23))).toBe("2027-01");
  });

  it("names every month once where February cuts both days short", () => {
    const closings = ["2027-01-30", "2027-02-28", "2027-03-30"];

    const named = closings.map((closing) => statementMonth(closing, days(30, 31)));

    expect(named).toEqual(["2027-01", "2027-02", "2027-03"]);
  });

  it("steps a month to the statement beside", () => {
    expect(monthBeside("2027-01", -1)).toBe("2026-12");
    expect(monthBeside("2026-12", 1)).toBe("2027-01");
  });
});
