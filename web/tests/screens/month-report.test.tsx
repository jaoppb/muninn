import { fireEvent, screen, within } from "@testing-library/preact";
import { beforeEach, describe, expect, it } from "vitest";
import { violations } from "../components/support.tsx";
import {
  accountsPage,
  december,
  dollars,
  main,
  monthKey,
  reais,
  report,
  visit,
} from "./month-support.tsx";

// The URL contract the entries list reads (#29).
const period = "from=2026-12-01&to=2026-12-31";
const usd = "accountId=a-usd&accountId=a-cash";
const market = /mercado/u;
const travel = /viagem/u;
const salary = "t-salario";
const bare = /Untagged/u;
const one = () => ({ [monthKey(december)]: report(december, reais) });
const two = () => ({ [monthKey(december)]: report(december, reais, dollars) });

beforeEach(() => {
  localStorage.clear();
});

const hrefs = (name: string | RegExp) =>
  screen.getAllByRole("link", { name }).map((link) => link.getAttribute("href"));

const rows = (list: Element) => [...list.children].map((row) => row.textContent);

async function tagCard(): Promise<HTMLElement> {
  const heading = await screen.findByRole("heading", { name: "By tag" });
  return heading.closest("section") as HTMLElement;
}

describe("a month with one currency", () => {
  it("shows the totals and no accessibility violations", async () => {
    const { container } = visit(one());

    await screen.findByText("R$3,367.10");
    expect(screen.getByText("R$8,500.00", { selector: "p" })).toBeTruthy();
    expect(screen.getByText("R$5,132.90")).toBeTruthy();
    expect(screen.queryByText("Totals in BRL")).toBeNull();
    expect(await violations(container)).toEqual([]);
  });

  it("links each total card to its entries", async () => {
    visit(one());
    await screen.findByText("R$3,367.10");

    expect(hrefs("View entries")).toEqual([
      `/entries?${period}&kind=income`,
      `/entries?${period}&kind=expense`,
    ]);
  });

  it("lists tags largest first, the untagged last and without a link", async () => {
    visit(one());
    const card = await tagCard();

    expect(rows(within(card).getByRole("list"))).toEqual([
      "mercadoR$2,340.30",
      "casaR$1,820.00",
      "UntaggedR$332.00",
    ]);
    expect(within(card).getByRole("link", { name: market }).getAttribute("href")).toBe(
      `/entries?${period}&kind=expense&tagId=t-mercado`,
    );
    expect(within(card).queryByRole("link", { name: bare })).toBeNull();
    expect(card.textContent).toContain("An entry with several tags counts in each of them.");
  });
});

// The month with a home icon on one tag and a bank's on every account.
function redrawn() {
  const tags = reais.byTag.tags.map((row) =>
    row.tag.id === "t-casa"
      ? { ...row, tag: { ...row.tag, look: { icon: "home", color: null } } }
      : row,
  );
  const look = { icon: "brand-nubank", color: null };
  const accounts = reais.accounts.map((row) => ({ ...row, account: { ...row.account, look } }));
  return { ...reais, byTag: { ...reais.byTag, tags }, accounts };
}

describe("the breakdowns of a month", () => {
  it("draws the icons the report answers for tags and accounts", async () => {
    visit({ [monthKey(december)]: report(december, redrawn()) });
    const card = await tagCard();

    const drawn = within(card)
      .getAllByRole("listitem")
      .map((row) => row.querySelector("[data-icon]")?.getAttribute("data-icon"));

    expect(drawn).toEqual(["tag", "home", undefined]);
    expect(
      screen
        .getByRole("table", { name: "By account" })
        .querySelector("[data-icon]")
        ?.getAttribute("data-icon"),
    ).toBe("brand-nubank");
  });

  it("draws the icon of its bank for an account with none", async () => {
    const at = { ...main, bank: { ...main.bank, look: { icon: "brand-nubank", color: null } } };
    visit({ ...one(), "GET /accounts": accountsPage(at) });
    const table = await screen.findByRole("table", { name: "By account" });

    expect(table.querySelector("[data-icon]")?.getAttribute("data-icon")).toBe("brand-nubank");
  });

  it("switches the tags to income, marking an archived one", async () => {
    visit(one());
    const card = await tagCard();

    fireEvent.click(within(card).getByRole("radio", { name: "Income" }));

    expect(rows(within(card).getByRole("list"))).toEqual([
      ["salário", "Archived", "R$8,500.00"].join(""),
    ]);
    expect(within(card).getByRole("link").getAttribute("href")).toBe(
      `/entries?${period}&kind=income&tagId=${salary}`,
    );
  });

  it("links an account to its entries", async () => {
    visit(one());
    await screen.findByRole("table", { name: "By account" });

    expect(hrefs("Conta corrente")).toEqual([
      `/entries?${period}&accountId=a-main`,
      `/entries?${period}&accountId=a-main`,
    ]);
    expect(screen.queryByText("Balances start at each account's opening date.")).toBeNull();
  });
});

describe("a month with two currencies", () => {
  it("repeats the breakdowns for each, with no accessibility violations", async () => {
    const { container } = visit(two());

    await screen.findByText("$890.00");
    expect(screen.getAllByRole("heading", { name: "Totals in BRL" })).toHaveLength(2);
    expect(screen.getAllByRole("heading", { name: "Totals in USD" })).toHaveLength(2);
    expect(screen.getAllByRole("heading", { name: "By tag" })).toHaveLength(2);
    expect(screen.getAllByRole("table", { name: "By account" })).toHaveLength(2);
    expect(await violations(container)).toEqual([]);
  });

  it("narrows the total and tag links to the accounts of the currency", async () => {
    visit(two());
    await screen.findByText("$890.00");

    expect(hrefs("View entries").slice(2)).toEqual([
      `/entries?${period}&kind=income&${usd}`,
      `/entries?${period}&kind=expense&${usd}`,
    ]);
    expect(hrefs(travel)).toEqual([`/entries?${period}&kind=expense&tagId=t-viagem&${usd}`]);
  });

  it("says why a balance is missing before the opening date", async () => {
    visit(two());
    await screen.findByText("$890.00");

    const [, table] = screen.getAllByRole("table", { name: "By account" });
    const [, wise] = within(table as HTMLElement).getAllByRole("row");
    expect(within(wise as HTMLElement).getAllByText("Not opened yet")).toHaveLength(2);
    expect(screen.getAllByText("Balances start at each account's opening date.")).toHaveLength(1);
  });
});
