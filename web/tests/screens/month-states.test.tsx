import { fireEvent, screen, waitFor, within } from "@testing-library/preact";
import { beforeEach, describe, expect, it } from "vitest";
import { monthOf, today } from "../../src/i18n/date.ts";
import { violations } from "../components/support.tsx";
import { bank, pickBank } from "./accounts-support.tsx";
import { choose, field, press, ready, type } from "./entry-support.tsx";
import {
  accountsPage,
  december,
  main,
  money,
  monthKey,
  reais,
  report,
  totals,
  visit,
} from "./month-support.tsx";
import { answer, refusal, session, status, user } from "./support.tsx";

const serverError = 500;
const november = "2026-11";
const quiet = {
  ...reais,
  totals: { ...totals(0, 0), net: money(0) },
  byTag: { tags: [], overlap: false, untagged: totals(0, 0) },
};

beforeEach(() => {
  localStorage.clear();
});

describe("choosing the month", () => {
  it("opens on the current month", async () => {
    const current = monthOf(today());
    const { sent } = visit({ [monthKey(current)]: report(current, reais) }, "/");

    await screen.findByText("R$3,367.10");
    expect(sent(monthKey(current))).toHaveLength(1);
  });

  it("treats a month it cannot read as the current one", async () => {
    const current = monthOf(today());
    visit({ [monthKey(current)]: report(current, reais) }, "/?month=2026-13");

    expect(await screen.findByText("R$3,367.10")).toBeTruthy();
  });

  it("moves to the month before, keeping it in the address", async () => {
    const { sent } = visit({
      [monthKey(december)]: report(december, reais),
      [monthKey(november)]: report(november, {
        ...reais,
        totals: { ...reais.totals, net: money(100) },
      }),
    });
    await screen.findByText("R$3,367.10");

    fireEvent.click(screen.getByRole("button", { name: "Previous month" }));

    await screen.findByText("R$1.00");
    expect(screen.getByText("November 2026", { selector: "[aria-live]" })).toBeTruthy();
    expect(location.search).toBe("?month=2026-11");
    expect(sent(monthKey(november))).toHaveLength(1);
  });
});

describe("a month with nothing to show", () => {
  it("says it is loading", async () => {
    visit({ [monthKey(december)]: "unreachable" });

    expect((await screen.findByRole("status")).textContent).toBe("Loading…");
  });

  it("offers to try again when the server cannot answer", async () => {
    const { container } = visit({
      [monthKey(december)]: [refusal(serverError, "internal_error"), report(december, reais)],
    });

    const alert = await screen.findByRole("alert");
    expect(alert.textContent).toContain("Could not load this month");
    expect(await violations(container)).toEqual([]);
    fireEvent.click(within(alert).getByRole("button", { name: "Try again" }));

    expect(await screen.findByText("R$3,367.10")).toBeTruthy();
  });
});

describe("an empty month", () => {
  it("offers to add to a month without entries", async () => {
    const { container } = visit({
      [monthKey(december)]: report(december, quiet),
      "GET /accounts": accountsPage(main),
    });

    const title = await screen.findByRole("heading", { name: "Nothing in December 2026" });
    expect(await violations(container)).toEqual([]);
    fireEvent.click(
      within(title.parentElement as HTMLElement).getByRole("button", { name: "Add" }),
    );

    expect(screen.getByRole("dialog", { name: "Add entry" })).toBeTruthy();
  });

  it("writes the month in lower case in a Portuguese sentence", async () => {
    visit({
      "GET /sessions/current": answer({ ...session, user: { ...user, locale: "pt-BR" } }),
      [monthKey(december)]: report(december),
      "GET /accounts": accountsPage(main),
    });

    expect(await screen.findByRole("heading", { name: "Nada em dezembro de 2026" })).toBeTruthy();
  });

  it("asks for an account first, then reads the month again", async () => {
    const { sent } = visit({
      [monthKey(december)]: report(december),
      "GET /accounts": [accountsPage(), accountsPage(main)],
      "GET /banks": accountsPage(bank("n1", "Nubank")),
      "POST /accounts": answer(main, status.created),
    });

    await screen.findByRole("heading", { name: "Open an account first" });
    fireEvent.click(screen.getByRole("button", { name: "Open account" }));
    type(field("Name"), "Conta corrente");
    await pickBank("Nubank");
    press("Open account");

    await screen.findByRole("heading", { name: "Nothing in December 2026" });
    expect(screen.queryByRole("dialog")).toBeNull();
    expect(screen.getByText("Account opened")).toBeTruthy();
    expect(sent(monthKey(december))).toHaveLength(2);
  });
});

describe("saving from Add", () => {
  it("reads the month again behind what is shown", async () => {
    const page = accountsPage(main);
    const named = accountsPage({ id: "p", name: "Padaria", archivedAt: null, version: 1 });
    visit({
      [monthKey(december)]: [
        report(december, reais),
        report(december, { ...reais, totals: { ...reais.totals, net: money(100) } }),
      ],
      "GET /accounts": page,
      "GET /cards": accountsPage(),
      "GET /places": named,
      "GET /sources": accountsPage(),
      "GET /tags": accountsPage(),
      "POST /expenses": answer({}, status.created),
    });
    await screen.findByText("R$3,367.10");

    fireEvent.click(screen.getAllByRole("button", { name: "Add" })[0] as HTMLElement);
    await ready();
    type(field("Amount"), "10.00");
    await choose("Place", "padaria");
    press("Save");

    await waitFor(() => expect(screen.getByText("R$1.00")).toBeTruthy());
  });
});
