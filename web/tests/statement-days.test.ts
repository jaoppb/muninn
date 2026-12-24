// @vitest-environment node
import { describe, expect, it } from "vitest";
import { statementDates } from "../src/screens/entry/statement-days.ts";

// The months of the statements a purchase of `date` in three installments would be on.
const months = (date: string, closingDay: number, dueDay: number): string[] =>
  statementDates(date, { closingDay, dueDay }, 3).map(({ month }) => month);

describe("the month a previewed statement is named by", () => {
  it("is that of the normal due day, whatever a weekend moves", () => {
    // Due on 1 February, 1 March and 30 March.
    expect(months("2027-01-01", 23, 30)).toEqual(["2027-01", "2027-02", "2027-03"]);
  });

  it("is February for a due day February does not have", () => {
    for (const due of [29, 30, 31]) {
      expect(months("2027-02-01", 23, due)[0], String(due)).toBe("2027-02");
    }
  });

  it("is the month after the closing when the due day is not after the closing day", () => {
    expect(months("2026-12-01", 23, 5)[0]).toBe("2027-01");
    expect(months("2026-12-01", 23, 23)[0]).toBe("2027-01");
  });

  it("names every month once where February cuts both days short", () => {
    expect(months("2027-01-01", 30, 31)).toEqual(["2027-01", "2027-02", "2027-03"]);
  });
});
