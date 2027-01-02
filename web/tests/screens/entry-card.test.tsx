import { fireEvent, screen } from "@testing-library/preact";
import { beforeEach, describe, expect, it } from "vitest";
import { violations } from "../components/support.tsx";
import { page } from "./cards-support.tsx";
import { choose, expense, listed, show } from "./entries-support.tsx";
import { add, ana, closed, control, fill, press, ready, sentBody } from "./entry-card-support.tsx";
import { answer } from "./support.tsx";
import { inDialog } from "./transfers-support.tsx";

const firstOfThree = /First of R\$333\.34, then 2 of R\$333\.33/u;
const spread = "One on each statement, from December to February.";
const uses = "Uses R$1,000.00 of the limit now. R$3,300.10 left.";

beforeEach(() => {
  localStorage.clear();
});

describe("an expense on a card", () => {
  it("offers the cards to pay with, the only one chosen", async () => {
    await add();

    const paidWith = inDialog().getByRole("combobox", { name: "Paid with" });
    expect(paidWith.textContent).toBe("Nubank da Ana");
    expect(control("Installments").value).toBe("1");
  });

  it("says which statement one payment goes into", async () => {
    await add();
    await fill("182.40");

    const said = inDialog().getByText("Goes into the December statement, due 12/30.");

    expect(said).toBeTruthy();
  });

  it("goes into the next statement from the closing day on, named by when it is due", async () => {
    await add();
    await fill("10.00", "12/23/2026");

    // 30 January 2027 is a Saturday: due on Monday, 1 February, and still January's.
    expect(inDialog().getByText("Goes into the January statement, due 02/01.")).toBeTruthy();
  });

  it("previews the installments, with no accessibility violations", async () => {
    await add();
    await fill("1000.00");

    fireEvent.input(control("Installments"), { target: { value: "3" } });

    expect(inDialog().getByText(firstOfThree)).toBeTruthy();
    expect(inDialog().getByText(spread)).toBeTruthy();
    expect(inDialog().getByText(uses)).toBeTruthy();
    expect(await violations(document.body)).toEqual([]);
  });

  it("is sent on the card, in installments and with no method", async () => {
    const { sent } = await add();
    await fill("1000.00");
    fireEvent.input(control("Installments"), { target: { value: "3" } });

    press("Save");

    await closed();
    const body = await sentBody(sent("POST /expenses"));
    expect(body.paidFrom).toEqual({
      type: "credit_card",
      cardId: "c1",
      installments: { count: 3 },
    });
    expect(body.value).toEqual({ minorUnits: 100_000, currency: "BRL" });
  });
});

describe("an expense with no card to pay it", () => {
  it("says to add a card when there is none", async () => {
    await add([]);

    expect(inDialog().getByText("You have no card yet. Add one in Cards.")).toBeTruthy();
    expect(inDialog().queryByLabelText("Installments")).toBeNull();
  });
});

const onCard = (closing: string) =>
  expense("1", {
    paidFrom: {
      type: "credit_card",
      cardId: "c1",
      installments: { count: 3, cancelledAfter: null },
      statement: { closingDate: closing, month: closing.slice(0, 7) },
      refunds: {
        refunded: { minorUnits: 0, currency: "BRL" },
        refundable: { minorUnits: 18_240, currency: "BRL" },
      },
    },
  });

async function amend(closing: string) {
  const app = show({
    "GET /cards": page([ana]),
    "GET /entries": listed([onCard(closing)]),
    "PUT /expenses/1": answer({}),
  });
  await choose("Padaria Central", "Amend");
  await screen.findByRole("dialog", { name: "Amend entry" });
  await ready();
  return app;
}

describe("amending a purchase", () => {
  it("keeps the card and the installments it has", async () => {
    const { sent } = await amend("2999-01-23");
    expect(control("Installments").value).toBe("3");
    expect(control("Amount").disabled).toBe(false);

    press("Save");

    await closed();
    const body = await sentBody(sent("PUT /expenses/1"));
    expect(body.paidFrom).toEqual({
      type: "credit_card",
      cardId: "c1",
      installments: { count: 3 },
    });
  });

  it("locks what is billed once a statement of it has closed", async () => {
    await amend("2026-01-23");

    for (const label of ["Amount", "Date", "Installments", "Payment method", "Paid with"]) {
      expect(control(label).disabled, label).toBe(true);
    }
    expect(control("Note (optional)").disabled).toBe(false);
    expect(
      inDialog().getByText(
        "A statement of this purchase has closed: only note, tags and place change.",
      ),
    ).toBeTruthy();
  });
});
