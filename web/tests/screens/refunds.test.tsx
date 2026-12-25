import { fireEvent, screen, waitFor } from "@testing-library/preact";
import { beforeEach, describe, expect, it } from "vitest";
import { violations } from "../components/support.tsx";
import { card, page, reais } from "./cards-support.tsx";
import { choose, listed, show } from "./entries-support.tsx";
import { bought, credit, line, line599, openStatement, pick, refund } from "./refunds-support.tsx";
import { detail, fill, inDialog, press, statementKey } from "./statements-support.tsx";
import { answer, refusal, status } from "./support.tsx";

beforeEach(() => {
  localStorage.clear();
});

const closed = () => waitFor(() => expect(screen.queryByRole("dialog")).toBeNull());
const field = (label: string) => inDialog().getByLabelText<HTMLInputElement>(label);
const arrived = () => waitFor(() => expect(inDialog().getByLabelText("Amount")).toBeTruthy());
const precondition = 412;
const refused = 422;
const refundedLine = /R\$599\.60 refunded/u;
const question = /^Void this refund of R\$30\.00\?/u;
const listedBack = /R\$30\.00 refunded/u;

describe("refunding a purchase", () => {
  it("starts from what is left, today and the card's rule, then records it", async () => {
    const { sent } = openStatement({}, { "POST /refunds": answer(refund(), status.created) });
    await pick("Padaria Central", "Refund");
    await arrived();

    expect(
      inDialog().getByText("Padaria Central · R$599.60 in 4 installments, on 11/15"),
    ).toBeTruthy();
    expect(field("Amount").value).toBe("599.60");
    expect(field("Drop the last installments").checked).toBe(true);
    expect(await violations(document.body)).toEqual([]);

    fill("Amount", "30.00");
    fireEvent.click(field("Lower every installment"));
    press("Refund");

    await closed();
    expect(await screen.findByText("Refund recorded")).toBeTruthy();
    const body = await sent("POST /refunds")[0]?.json();
    expect(body).toMatchObject({
      expenseId: "e1",
      value: reais(3000),
      installmentRefund: "spread",
      note: null,
    });
  });

  it("asks no rule for a purchase in one payment", async () => {
    openStatement({}, { "GET /expenses/e1": answer(bought(0, 1)) });
    await pick("Padaria Central", "Refund");
    await arrived();

    expect(inDialog().queryByRole("radio")).toBeNull();
  });
});

describe("a refund that cannot be made", () => {
  it("says a refusal at the field it is about", async () => {
    openStatement({}, { "POST /refunds": refusal(refused, "refund_exceeds_purchase") });
    await pick("Padaria Central", "Refund");
    await arrived();

    press("Refund");

    const said = "The refunds cannot be more than the purchase.";
    expect(await inDialog().findByText(said)).toBeTruthy();
    expect(field("Amount").getAttribute("aria-invalid")).toBe("true");
  });

  it("offers to try again when the purchase cannot be read", async () => {
    openStatement({}, { "GET /expenses/e1": "unreachable" });
    await pick("Padaria Central", "Refund");

    expect(await inDialog().findByText("Could not load the purchase.")).toBeTruthy();
    expect(inDialog().getByRole("button", { name: "Try again" })).toBeTruthy();
  });

  it("is not offered once everything came back", async () => {
    openStatement({ purchases: [line599(59_960)] });
    fireEvent.click(await screen.findByRole("button", { name: "Actions for Padaria Central" }));

    expect(screen.queryByRole("menuitem", { name: "Refund" })).toBeNull();
    expect(screen.getByText(refundedLine)).toBeTruthy();
  });
});

describe("the refunds of a statement", () => {
  const menu = "Actions for refund at Padaria Central";

  it("lists them with what they take off when that is not the whole refund", async () => {
    openStatement({ refunds: [line({ credit: reais(1000) })] });

    expect(await screen.findByRole("heading", { name: "Refunds" })).toBeTruthy();
    expect(screen.getByText("11/20 · R$10.00 off this statement")).toBeTruthy();
    expect(screen.getByText("− R$30.00")).toBeTruthy();
    expect(await violations(document.body)).toEqual([]);
  });

  it("is absent while there is none", async () => {
    openStatement();
    await screen.findByRole("heading", { name: "Purchases" });

    expect(screen.queryByRole("heading", { name: "Refunds" })).toBeNull();
  });

  it("says a closed statement cannot change, and offers nothing", async () => {
    openStatement({ status: "closed", refunds: [line()] });

    expect(await screen.findByText("11/20 · Statement closed: it can't change")).toBeTruthy();
    expect(screen.queryByRole("button", { name: menu })).toBeNull();
  });

  it("reads a total below zero as a credit with nothing to pay", async () => {
    openStatement(
      {},
      {
        [statementKey(credit.period.closingDate)]: answer(
          detail(credit, {
            purchases: [],
            carried: { line: reais(0), credit: reais(2000) },
          }),
        ),
      },
    );

    expect(await screen.findByText("Credit on this statement")).toBeTruthy();
    expect(screen.getByText("R$50.00")).toBeTruthy();
    expect(screen.getByText("Nothing to pay. It comes off the next statement.")).toBeTruthy();
    expect(screen.getByText("From an earlier statement")).toBeTruthy();
  });
});

describe("changing a refund", () => {
  it("amends a refund at the version read, keeping its own rule", async () => {
    const { sent } = openStatement(
      { purchases: [line599(3000)], refunds: [line()] },
      {
        "GET /expenses/e1": answer(bought(3000)),
        "PUT /refunds/r1": answer(refund()),
      },
    );
    await pick("refund at Padaria Central", "Amend");
    await arrived();

    expect(field("Amount").value).toBe("30.00");
    expect(inDialog().getByText("You can still refund up to R$599.60.")).toBeTruthy();
    expect(field("Lower every installment").checked).toBe(true);
    press("Save");

    await closed();
    expect(await screen.findByText("Refund saved")).toBeTruthy();
    expect(sent("PUT /refunds/r1")[0]?.headers.get("If-Match")).toBe('"5"');
  });

  it("asks before voiding, and sends the version read", async () => {
    const { sent } = openStatement(
      { refunds: [line()] },
      { "PUT /refunds/r1/voided": answer(refund()) },
    );
    await pick("refund at Padaria Central", "Void");
    await screen.findByRole("dialog", { name: "Void refund" });

    expect(inDialog().getByText(question)).toBeTruthy();
    press("Void");

    await closed();
    expect(await screen.findByText("Refund voided")).toBeTruthy();
    expect(sent("PUT /refunds/r1/voided")[0]?.headers.get("If-Match")).toBe('"5"');
  });

  it("reads the refund again when it moved on, and says so", async () => {
    const { sent } = openStatement(
      { refunds: [line()] },
      {
        "GET /refunds/r1": [answer(refund()), answer(refund({ version: 6 }))],
        "PUT /refunds/r1/voided": [refusal(precondition, "precondition_failed"), answer(refund())],
      },
    );
    await pick("refund at Padaria Central", "Void");
    await screen.findByRole("dialog", { name: "Void refund" });
    press("Void");
    await inDialog().findByText("This refund changed somewhere else. Check it and try again.");

    press("Void");

    await closed();
    expect(sent("PUT /refunds/r1/voided")[1]?.headers.get("If-Match")).toBe('"6"');
  });
});

describe("a purchase a refund holds in place", () => {
  const holds = "R$30.00 refunded. Void the refund to change the card or void this purchase.";
  const held = () => ({
    "GET /expenses/e1": answer(bought(3000)),
    "GET /tags": page([]),
    "GET /sources": page([]),
  });

  it("says so up front when voiding, which is disabled", async () => {
    openStatement({ purchases: [line599(3000)] }, held());
    await pick("Padaria Central", "Void");
    await screen.findByRole("dialog", { name: "Void entry" });

    expect(inDialog().getByText(holds)).toBeTruthy();
    expect(inDialog().getByRole<HTMLButtonElement>("button", { name: "Void" }).disabled).toBe(true);
  });

  it("says so in the amend dialog, which also offers the refund", async () => {
    openStatement({ purchases: [line599(3000)] }, held());
    await pick("Padaria Central", "Amend");
    await screen.findByRole("dialog", { name: "Amend entry" });
    expect(inDialog().getByText(holds)).toBeTruthy();

    press("Refund");

    expect(await screen.findByRole("dialog", { name: "Refund purchase" })).toBeTruthy();
  });

  it("refuses an amount below what came back at the amount", async () => {
    openStatement(
      { purchases: [line599(3000)] },
      { ...held(), "PUT /expenses/e1": refusal(refused, "expense_refunded") },
    );
    await pick("Padaria Central", "Amend");
    await screen.findByRole("dialog", { name: "Amend entry" });
    await waitFor(() =>
      expect(inDialog().getByRole<HTMLButtonElement>("button", { name: "Save" }).disabled).toBe(
        false,
      ),
    );
    fill("Amount", "10.00");
    press("Save");

    const said = "The refunds cannot be more than the purchase.";
    expect(await inDialog().findByText(said)).toBeTruthy();
    expect(field("Amount").getAttribute("aria-invalid")).toBe("true");
  });
});

describe("refunds in the Entries list", () => {
  const listedPurchase = (refunded: number) => ({ ...bought(refunded), type: "expense" });
  const entries = (refunded: number) =>
    show({
      "GET /entries": listed([listedPurchase(refunded)]),
      "GET /expenses/e1": answer(bought(refunded)),
      "GET /cards/c1": answer(card("c1", "Nubank da Ana")),
    });

  it("says what came back and offers to refund the rest", async () => {
    entries(3000);
    await screen.findByText("Padaria Central");

    expect(screen.getAllByText(listedBack).length).toBeGreaterThan(0);
    await choose("Padaria Central", "Refund");

    expect(await screen.findByRole("dialog", { name: "Refund purchase" })).toBeTruthy();
    await arrived();
    expect(field("Amount").value).toBe("569.60");
  });
});
