import { fireEvent, screen, waitFor, within } from "@testing-library/preact";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { violations } from "../components/support.tsx";
import { expense, income, listed, main, queryOf, show } from "./entries-support.tsx";
import { bakery, market, page } from "./entry-support.tsx";
import { choose } from "./select-support.ts";
import { portugueseSession, user } from "./support.tsx";

beforeEach(() => {
  localStorage.clear();
  vi.useFakeTimers({ toFake: ["Date"] });
  vi.setSystemTime(new Date("2026-12-22T12:00:00"));
  return () => vi.useRealTimers();
});

const select = (label: string) => screen.getByLabelText<HTMLButtonElement>(label);
const period = (reads: string, label = "Period") =>
  screen.getByRole("button", { name: `${label}: ${reads}` });

const lastQuery = (sent: (key: string) => Request[]) => queryOf(sent("GET /entries").at(-1));

const rows = () => screen.getAllByRole("listitem").map((row) => row.textContent);

describe("the entries list", () => {
  it("shows the current month, naming what each row points at", async () => {
    const { sent, container } = show();

    await screen.findByText("Padaria Central");

    expect(Object.fromEntries(lastQuery(sent))).toEqual({
      from: "2026-12-01",
      to: "2026-12-31",
      limit: "50",
    });
    expect(rows()[0]).toContain("mercado");
    expect(rows()[0]).toContain("Conta corrente");
    expect(rows()[1]).toContain("Empresa Ltda");
    expect(period("December 2026")).toBeTruthy();
    expect(await violations(container)).toEqual([]);
  });

  it("opens already filtered by a month view link", async () => {
    const link = new URLSearchParams([
      ["from", "2026-11-01"],
      ["to", "2026-11-30"],
      ["kind", "expense"],
      ["tagId", "t"],
      ["accountId", "a"],
      ["accountId", "z"],
    ]);
    const { sent } = show({}, `/entries?${link}`);

    await screen.findByText("Padaria Central");

    const query = lastQuery(sent);
    expect(query.get("from")).toBe("2026-11-01");
    expect(query.get("to")).toBe("2026-11-30");
    expect(query.get("kind")).toBe("expense");
    expect(query.getAll("accountId")).toEqual(["a", "z"]);
    expect(query.getAll("tagId")).toEqual(["t"]);
    expect(period("November 2026")).toBeTruthy();
    expect(select("Kind").value).toBe("expense");
    expect(screen.getByRole("button", { name: "Account: 2 accounts" })).toBeTruthy();
    expect(screen.getByRole("button", { name: "Tag: mercado" })).toBeTruthy();
  });

  it("asks for everything and keeps that in the address", async () => {
    const { sent } = show();
    await screen.findByText("Padaria Central");

    fireEvent.click(period("December 2026"));
    fireEvent.click(screen.getByRole("button", { name: "All time" }));

    await waitFor(() => expect(location.search).toBe("?period=all"));
    await waitFor(() => expect(lastQuery(sent).has("from")).toBe(false));
  });
});

describe("an expense charged on a card", () => {
  const carded = expense("1", {
    paidFrom: {
      type: "credit_card",
      cardId: "c",
      installments: { count: 1, cancelledAfter: null },
      statement: { closingDate: "2027-01-10", month: "2027-01" },
      refunds: {
        refunded: { minorUnits: 0, currency: "BRL" },
        refundable: { minorUnits: 18_240, currency: "BRL" },
      },
    },
  });

  it("is named as such and can be amended and voided", async () => {
    show({ "GET /entries": listed([carded]) });

    await screen.findByText("Padaria Central");

    expect(rows()[0]).toContain("Credit card");
    expect(screen.getAllByRole("listitem")[0]?.querySelector('[data-icon="card"]')).not.toBeNull();
    fireEvent.click(screen.getByRole("button", { name: "Actions for Padaria Central" }));
    expect(screen.getByRole("menuitem", { name: "Void" })).toBeTruthy();
    expect(screen.getByRole("menuitem", { name: "Amend" })).toBeTruthy();
  });
});

describe("the filter row at rest", () => {
  it("reads the period and the unused filters short enough for one line", async () => {
    show({}, "/entries?period=all");
    await screen.findByText("Padaria Central");

    expect(period("All time")).toBeTruthy();
    for (const name of ["Previous month", "Next month"]) {
      expect(screen.getByRole<HTMLButtonElement>("button", { name }).disabled).toBe(true);
    }
    for (const name of ["Account", "Tag", "Method"]) {
      expect(screen.getByRole("button", { name: `${name}: All` })).toBeTruthy();
    }
  });
});

describe("filtering the entries", () => {
  it("opens already searching what the address asks", async () => {
    const { sent } = show({}, "/entries?search=pada");

    await screen.findByText("Padaria Central");

    expect(lastQuery(sent).get("search")).toBe("pada");
    expect(screen.getByLabelText<HTMLInputElement>("Search").value).toBe("pada");
  });

  it("writes each filter to the address and sends it", async () => {
    const { sent } = show();
    await screen.findByText("Padaria Central");

    choose(select("Kind"), "Income");
    fireEvent.click(screen.getByRole("button", { name: "Account: All" }));
    fireEvent.click(screen.getByRole("checkbox", { name: "Antiga" }));
    fireEvent.click(screen.getByRole("button", { name: "Tag: All" }));
    fireEvent.click(screen.getByRole("checkbox", { name: "viagem" }));
    fireEvent.click(screen.getByRole("checkbox", { name: "Show voided" }));
    fireEvent.input(screen.getByLabelText("Search"), { target: { value: "pada" } });

    await waitFor(() => expect(lastQuery(sent).get("search")).toBe("pada"));
    const query = lastQuery(sent);
    expect(query.get("kind")).toBe("income");
    expect(query.get("accountId")).toBe("z");
    expect(query.get("tagId")).toBe("v");
    expect(query.get("state")).toBe("all");
    expect([...new URLSearchParams(location.search).keys()]).toEqual([
      "kind",
      "search",
      "state",
      "tagId",
      "accountId",
    ]);
  });

  it("applies the narrow sheet's filters together, and clears them to all time", async () => {
    show();
    await screen.findByText("Padaria Central");

    fireEvent.click(screen.getByRole("button", { name: "Filters" }));
    const sheet = within(screen.getByRole("dialog", { name: "Filters" }));
    choose(sheet.getByLabelText("Kind"), "Expense");
    expect(location.search).toBe("");
    fireEvent.click(sheet.getByRole("button", { name: "Apply" }));

    await waitFor(() => expect(location.search).toBe("?kind=expense"));
    fireEvent.click(screen.getByRole("button", { name: "Filters" }));
    fireEvent.click(
      within(screen.getByRole("dialog")).getByRole("button", { name: "Clear filters" }),
    );
    await waitFor(() => expect(location.search).toBe("?period=all"));
  });
});

describe("the pages and rows of the entries", () => {
  it("adds the next page under the rows shown, and offers to try again", async () => {
    const more = listed([expense("3", { date: "2026-12-01" })]);
    const { sent } = show({
      "GET /entries": [listed([expense("1")], "c1"), { status: 503, body: {} }, more],
    });

    fireEvent.click(await screen.findByRole("button", { name: "Load more" }));
    expect((await screen.findByRole("alert")).textContent).toBe("Could not load more entries.");
    fireEvent.click(screen.getByRole("button", { name: "Try again" }));

    await waitFor(() => expect(rows()).toHaveLength(2));
    expect(lastQuery(sent).get("cursor")).toBe("c1");
    expect(screen.queryByRole("button", { name: "Load more" })).toBeNull();
  });

  it("offers no action on a voided entry", async () => {
    show(
      { "GET /entries": listed([income("2", { voidedAt: "2026-12-20T12:00:00.000Z" })]) },
      "/entries?state=all",
    );

    await screen.findByText("Voided");

    expect(screen.queryByRole("button", { name: "Actions for Empresa Ltda" })).toBeNull();
  });
});

describe("the entries list with nothing to show", () => {
  it("invites the first entry when nothing was ever recorded", async () => {
    const { sent } = show({ "GET /entries": listed([]) });

    await screen.findByRole("heading", { name: "No entries yet" });

    expect(queryOf(sent("GET /entries").at(-1)).get("state")).toBe("all");
    expect(queryOf(sent("GET /entries").at(-1)).get("limit")).toBe("1");
  });

  it("says nothing matches when entries exist elsewhere, and clears the filters", async () => {
    show({ "GET /entries": [listed([]), listed([expense("1")])] });

    await screen.findByRole("heading", { name: "No entries match" });
    fireEvent.click(screen.getByRole("button", { name: "Clear filters" }));

    await screen.findByText("Padaria Central");
    expect(location.search).toBe("?period=all");
  });

  it("reads again when the server could not answer and the person asks", async () => {
    show({ "GET /entries": ["unreachable" as const, listed([expense("1")])] as never });

    fireEvent.click(await screen.findByRole("button", { name: "Try again" }));

    expect(await screen.findByText("Padaria Central")).toBeTruthy();
  });
});

describe("the entries list and the person", () => {
  it("speaks Portuguese", async () => {
    show({ "GET /sessions/current": { status: 200, body: portugueseSession } });

    await screen.findByText("Padaria Central");

    expect(screen.getByRole("button", { name: "Conta: Todas" })).toBeTruthy();
    expect(period("Dezembro de 2026", "Período")).toBeTruthy();
  });

  it("comes back to the filtered list after signing in", async () => {
    const { signedOut, answer, session, status } = await import("./support.tsx");
    show(
      { ...signedOut(), "POST /sessions": answer(session, status.created) },
      "/entries?kind=expense",
    );

    fireEvent.input(await screen.findByLabelText("Email"), { target: { value: user.email } });
    fireEvent.input(screen.getByLabelText("Password"), { target: { value: "password" } });
    fireEvent.click(screen.getByRole("button", { name: "Sign in" }));

    await screen.findByText("Padaria Central");
    expect(location.search).toBe("?kind=expense");
  });
});

const accountFilter = /^Account:/u;

describe("the icons of the rows", () => {
  const drawn = (row: Element): (string | null)[] =>
    [...row.querySelectorAll("[data-icon]")].map((each) => each.getAttribute("data-icon"));

  it("draws the chosen icon of the place, source, tags and account, else the default", async () => {
    show({
      "GET /accounts": page([{ ...main, look: { icon: "wallet", color: null } }]),
      "GET /places": page([{ ...bakery, look: { icon: "bakery", color: null } }]),
      "GET /tags": page([{ ...market, look: { icon: "supermarket", color: null } }]),
    });

    const [spent, earned] = await screen.findAllByRole("listitem");

    expect(drawn(spent as Element)).toEqual(["bakery", "wallet", "supermarket", "wallet"]);
    expect(drawn(earned as Element)).toEqual(["payer", "wallet", "wallet"]);
  });

  it("draws the icon of its bank for an account with none, in rows and filter", async () => {
    const at = { ...main, bank: { ...main.bank, look: { icon: "brand-nubank", color: null } } };
    show({ "GET /accounts": page([at]) });
    const [spent] = await screen.findAllByRole("listitem");

    fireEvent.click(screen.getByRole("button", { name: accountFilter }));

    expect(drawn(spent as Element)).toContain("brand-nubank");
    const choice = screen.getByRole("checkbox", { name: "Conta corrente" }).closest("label");
    expect(drawn(choice as Element)).toContain("brand-nubank");
  });
});
