import { screen, within } from "@testing-library/preact";
import { beforeEach, describe, expect, it } from "vitest";
import { violations } from "../components/support.tsx";
import { account, dialog, listKey, main, page, press, visit } from "./accounts-support.tsx";
import { refusal } from "./support.tsx";

const serverError = 500;
const old = account("b", "Conta antiga", { archivedAt: "2026-03-10T12:30:05.007Z" });

beforeEach(() => {
  localStorage.clear();
});

describe("the accounts list", () => {
  it("shows open accounts and archived ones apart, with no accessibility violations", async () => {
    const { container } = visit({ [listKey]: page([main, old]) });

    await screen.findByRole("heading", { name: "Archived" });

    const [first, second] = screen.getAllByRole("list").map((list) => list.textContent);
    expect(first).toContain("Conta corrente");
    expect(first).toContain("R$4,210.75");
    expect(second).toContain("Nubank · Archived");
    expect(await violations(container)).toEqual([]);
  });

  it("offers no action on an archived account", async () => {
    visit({ [listKey]: page([old]) });

    await screen.findByRole("heading", { name: "Archived" });

    expect(screen.queryByRole("button", { name: "Actions for Conta antiga" })).toBeNull();
  });

  it("reads every page, keeping the order of the server", async () => {
    const { sent } = visit({
      [listKey]: [page([main], "a"), page([account("c", "Carteira")])],
    });

    await screen.findByText("Carteira");

    const names = screen.getAllByRole("heading", { level: 3 }).map((found) => found.textContent);
    expect(names).toEqual(["Conta corrente", "Carteira"]);
    expect(new URL(sent(listKey)[1]?.url ?? "").searchParams.get("cursor")).toBe("a");
  });

  it("says that it is loading", async () => {
    visit({ [listKey]: page([]) });

    expect(await screen.findByText("Loading…", { selector: "span" })).toBeTruthy();
  });

  it("leads a first visit to opening an account", async () => {
    const { container } = visit({ [listKey]: page([]) });

    await screen.findByRole("heading", { name: "No accounts yet" });
    expect(await violations(container)).toEqual([]);
    press("Open account");

    expect(within(dialog()).getByLabelText("Name")).toBeTruthy();
  });

  it("offers to try again when the list cannot be read", async () => {
    visit({ [listKey]: [refusal(serverError, "internal_error"), page([main])] });

    await screen.findByRole("heading", { name: "Could not load your accounts" });
    press("Try again");

    expect(await screen.findByText("Conta corrente")).toBeTruthy();
  });
});

describe("the icon of an account", () => {
  it.each([
    ["brand-itau", "brand-itau"],
    [null, "bank"],
  ])("draws the icon %j of an account, not one guessed from its name", async (icon, drawn) => {
    const { container } = visit({ [listKey]: page([{ ...main, look: { icon, color: null } }]) });

    await screen.findByText("Conta corrente");

    expect(container.querySelector("article [data-icon]")?.getAttribute("data-icon")).toBe(drawn);
  });

  it("draws the icon of its bank for an account with none", async () => {
    const at = { ...main, bank: { ...main.bank, look: { icon: "brand-nubank", color: null } } };
    const { container } = visit({ [listKey]: page([at]) });

    await screen.findByText("Conta corrente");

    expect(container.querySelector("article [data-icon]")?.getAttribute("data-icon")).toBe(
      "brand-nubank",
    );
  });
});
