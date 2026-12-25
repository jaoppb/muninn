import { fireEvent, screen, waitFor, within } from "@testing-library/preact";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { violations } from "../components/support.tsx";
import { ana, card, dialog, page, press, type, visit } from "./cards-support.tsx";
import { answer, refusal, status } from "./support.tsx";

beforeEach(() => {
  localStorage.clear();
});

afterEach(() => {
  Reflect.deleteProperty(Element.prototype, "scrollIntoView");
});

const closed = () => waitFor(() => expect(screen.queryByRole("dialog")).toBeNull());
const body = async (requests: Request[]) =>
  (await requests.at(-1)?.clone().json()) as Record<string, unknown>;

async function openAdd(routes = {}) {
  const app = visit(routes);
  fireEvent.click(await screen.findByRole("button", { name: "Add card" }));
  await screen.findByRole("dialog", { name: "New card" });
  return app;
}

async function pickBank(): Promise<void> {
  const bank = within(dialog()).getByRole<HTMLInputElement>("combobox", { name: "Bank" });
  await waitFor(() => expect(bank.disabled).toBe(false));
  fireEvent.click(bank);
  fireEvent.click(screen.getByRole("option", { name: "Nubank" }));
}

function fill(): void {
  type("Card name", "Roxinho");
  type("Limit", "5000.00");
  type("Closing day", "23");
  type("Due day", "30");
}

describe("adding a card", () => {
  it("sends the terms with the product and the digits, and says so", async () => {
    const added = card("c9", "Roxinho");
    const { sent } = await openAdd({ "POST /cards": answer(added, status.created) });
    await pickBank();
    fireEvent.click(within(dialog()).getByRole("radio", { name: "Ultravioleta" }));
    fill();
    type("Last 4 digits (optional)", "4821");

    press("Add card");

    await closed();
    await screen.findByText("Card added");
    expect(await body(sent("POST /cards"))).toMatchObject({
      name: "Roxinho",
      issuer: { bankId: "n1", product: "ultravioleta", lastFour: "4821" },
      limit: { minorUnits: 500_000, currency: "BRL" },
      cycle: { closingDay: 23, dueDay: 30 },
      // The bank is a brand, which is suggested.
      look: { icon: "brand-nubank", color: null },
    });
  });

  it("draws the card being filled in, with no accessibility violations", async () => {
    const { container } = await openAdd();
    await pickBank();
    fill();

    const preview = within(dialog()).getByRole("figure", { name: "Preview of Roxinho" });

    expect(preview.textContent).toContain("Day 30");
    expect(await violations(container)).toEqual([]);
  });

  it("says what is missing and sends nothing", async () => {
    const { sent } = await openAdd();
    type("Closing day", "32");
    type("Last 4 digits (optional)", "12");

    press("Add card");

    await within(dialog()).findByText("Enter a name.");
    within(dialog()).getByText("Choose a bank", { selector: "[id$=note]" });
    expect(within(dialog()).getAllByText("Enter a day from 1 to 31.")).toHaveLength(2);
    within(dialog()).getByText("Enter exactly the last 4 digits.");
    expect(sent("POST /cards")).toHaveLength(0);
  });
});

describe("a card the server refuses", () => {
  it("brings the reason into view, above a long sheet", async () => {
    const shown = vi.fn();
    Element.prototype.scrollIntoView = shown;
    await openAdd({ "POST /cards": refusal(500, "internal_error") });
    await pickBank();
    fill();

    press("Add card");

    const said = await within(dialog()).findByRole("alert");
    await waitFor(() =>
      expect((shown.mock.contexts.at(-1) as Element | undefined)?.contains(said)).toBe(true),
    );
  });
});

describe("changing a card", () => {
  it("edits the terms at the version seen, with the currency fixed", async () => {
    const edited = card("c1", "Roxinho", { version: 2 });
    const drawn = card("c1", "Roxinho", { version: 3, icon: "brand-nubank" });
    const { sent } = visit({
      "PUT /cards/c1/details": answer(edited),
      // A card at a brand's bank is suggested its drawing, as an account is.
      "PUT /cards/c1/icon": answer(drawn),
    });
    fireEvent.click(await screen.findByRole("button", { name: "Edit" }));
    await screen.findByRole("dialog", { name: "Edit card" });
    expect(within(dialog()).getByLabelText<HTMLSelectElement>("Currency").disabled).toBe(true);
    within(dialog()).getByText("New days apply only to statements still open.");
    type("Card name", "Roxinho");

    press("Save");

    await closed();
    await screen.findByText("Card saved");
    expect(sent("PUT /cards/c1/details")[0]?.headers.get("If-Match")).toBe('"1"');
    expect(await body(sent("PUT /cards/c1/details"))).toEqual({
      name: "Roxinho",
      issuer: { bankId: "n1", product: "ultravioleta", lastFour: "4821" },
      limit: ana.limit,
      cycle: { closingDay: 23, dueDay: 30 },
    });
  });

  it("archives after asking", async () => {
    const gone = card("c1", "Nubank da Ana", { archivedAt: "2026-12-24T10:00:00.000Z" });
    const { sent } = visit({
      "GET /cards": [page([ana]), page([gone])],
      "PUT /cards/c1/archived": answer(gone),
    });
    fireEvent.click(await screen.findByRole("button", { name: "Archive" }));
    await screen.findByRole("dialog", { name: "Archive card" });

    press("Archive");

    await closed();
    await screen.findByText("Card archived");
    expect(sent("PUT /cards/c1/archived")[0]?.headers.get("If-Match")).toBe('"1"');
  });

  it("says when the card changed somewhere else", async () => {
    visit({ "PUT /cards/c1/archived": refusal(412, "precondition_failed") });
    fireEvent.click(await screen.findByRole("button", { name: "Archive" }));
    await screen.findByRole("dialog", { name: "Archive card" });

    press("Archive");

    const said = "This card changed somewhere else. Check it and try again.";
    expect(await within(dialog()).findByText(said)).toBeTruthy();
  });
});

describe("a card's rule for refunds in installments", () => {
  it("starts at one credit and is registered with the card", async () => {
    const added = card("c9", "Roxinho");
    const { sent } = await openAdd({ "POST /cards": answer(added, status.created) });
    await pickBank();
    fill();
    const credit = within(dialog()).getByRole<HTMLInputElement>("radio", { name: "One credit" });
    expect(credit.checked).toBe(true);
    fireEvent.click(within(dialog()).getByRole("radio", { name: "Lower every installment" }));

    press("Add card");

    await closed();
    expect(await body(sent("POST /cards"))).toMatchObject({ installmentRefund: "spread" });
  });

  it("is changed on its own, at the version the edit answered", async () => {
    const edited = card("c1", "Nubank da Ana", {
      version: 2,
      icon: "brand-nubank",
    });
    const { sent } = visit({
      "PUT /cards/c1/details": answer(edited),
      "PUT /cards/c1/installment-refund": answer(card("c1", "Nubank da Ana", { version: 3 })),
    });
    fireEvent.click(await screen.findByRole("button", { name: "Edit" }));
    await screen.findByRole("dialog", { name: "Edit card" });
    fireEvent.click(within(dialog()).getByRole("radio", { name: "Drop the next installments" }));

    press("Save");

    await closed();
    const changes = sent("PUT /cards/c1/installment-refund");
    expect(changes[0]?.headers.get("If-Match")).toBe('"2"');
    expect(await body(changes)).toEqual({ installmentRefund: "cancel_next" });
  });
});
