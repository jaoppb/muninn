import { screen } from "@testing-library/preact";
import { beforeEach, describe, expect, it } from "vitest";
import { fill, form, submit } from "./accounts-open-support.tsx";
import { account, openKey, type } from "./accounts-support.tsx";
import { choose } from "./select-support.ts";
import { answer, status } from "./support.tsx";

const yen = /¥1,500(?!\.)/u;
const dinars = /KWD\s1,234\.567/u;

beforeEach(() => {
  localStorage.clear();
});

describe("an account in a currency without 2 decimals", () => {
  it.each([
    { currency: "JPY", typed: "1,500", minorUnits: 1500, shown: yen },
    { currency: "KWD", typed: "1,234.567", minorUnits: 1_234_567, shown: dinars },
  ])("sends and shows $currency", async ({ currency, typed, minorUnits, shown }) => {
    const balance = { minorUnits, currency };
    const saved = account("n", "Poupança", { balance, opening: { balance, date: "2026-12-22" } });
    const { sent } = await form({ [openKey]: answer(saved, status.created) });
    await fill();
    choose(screen.getByLabelText("Currency"), new RegExp(`^${currency} `, "u"));
    type("Opening balance", typed);

    submit();

    await screen.findByText("Account opened");
    const body = await sent(openKey)[0]?.json();
    expect(body.opening.balance).toEqual(balance);
    expect(screen.getByText(shown)).toBeTruthy();
  });
});
