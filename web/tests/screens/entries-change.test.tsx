import { fireEvent, screen, waitFor, within } from "@testing-library/preact";
import { beforeEach, describe, expect, it } from "vitest";
import { violations } from "../components/support.tsx";
import { choose, expense, income, listed, old, show } from "./entries-support.tsx";
import { answer, refusal, status } from "./support.tsx";

beforeEach(() => {
  localStorage.clear();
});

const voidQuestion = /Void this income from Empresa Ltda\?/u;

const dialog = (name: string) => within(screen.getByRole("dialog", { name }));

const closed = () => waitFor(() => expect(screen.queryByRole("dialog")).toBeNull());

const sentBody = async (requests: Request[]) => (await requests.at(-1)?.clone().json()) as unknown;

async function amend(row = "Padaria Central") {
  await choose(row, "Amend");
  const form = dialog("Amend entry");
  await waitFor(() =>
    expect(form.getByRole<HTMLButtonElement>("button", { name: "Save" }).disabled).toBe(false),
  );
  return form;
}

describe("amending an entry", () => {
  it("is prefilled, without the kind or a second save, and replaces everything", async () => {
    const after = expense("1", { value: { minorUnits: 100, currency: "BRL" }, version: 2 });
    const { sent, container } = show({
      "GET /entries": [listed([expense("1", { note: "bread" })]), listed([after])],
      "PUT /expenses/1": answer(after),
    });

    const form = await amend();
    expect(form.getByLabelText<HTMLInputElement>("Amount").value).toBe("182.40");
    expect(form.getByLabelText<HTMLInputElement>("Note (optional)").value).toBe("bread");
    expect(form.queryByRole("radio")).toBeNull();
    expect(form.queryByRole("button", { name: "Save and add another" })).toBeNull();
    expect(form.getByRole("button", { name: "Cancel" })).toBeTruthy();
    expect(await violations(container)).toEqual([]);
    fireEvent.input(form.getByLabelText("Amount"), { target: { value: "1.00" } });
    fireEvent.click(form.getByRole("button", { name: "Save" }));

    await closed();
    expect(sent("PUT /expenses/1").at(-1)?.headers.get("If-Match")).toBe('"1"');
    expect(await sentBody(sent("PUT /expenses/1"))).toEqual({
      value: { minorUnits: 100, currency: "BRL" },
      date: "2026-12-22",
      paidFrom: { type: "account", accountId: "a", method: { type: "pix" } },
      placeId: "p",
      tagIds: ["t"],
      note: "bread",
    });
    expect(screen.getByText("Entry amended")).toBeTruthy();
    expect(await screen.findByText("− R$1.00")).toBeTruthy();
  });

  it("keeps the archived account, tag and method the entry already has", async () => {
    const kept = income("2", { accountId: old.id, tagIds: ["v"], method: { type: "ted" } });
    const { sent } = show({
      "GET /entries": listed([kept]),
      "PUT /incomes/2": answer(kept),
    });

    const form = await amend("Empresa Ltda");
    expect(form.getByLabelText<HTMLSelectElement>("Account").value).toBe("z");
    fireEvent.click(form.getByRole("button", { name: "Save" }));

    await closed();
    expect(sent("PUT /incomes/2").at(-1)?.headers.get("If-Match")).toBe('"2"');
    expect(await sentBody(sent("PUT /incomes/2"))).toMatchObject({
      accountId: "z",
      sourceId: "s",
      tagIds: ["v"],
      method: { type: "ted" },
    });
  });
});

describe("amending an entry changed elsewhere", () => {
  it("shows the latest values when it changed elsewhere, and saves from those", async () => {
    const latest = expense("1", { value: { minorUnits: 500, currency: "BRL" }, version: 3 });
    const { sent } = show({
      "PUT /expenses/1": [refusal(412, "precondition_failed"), answer(latest)],
      "GET /expenses/1": answer(latest),
    });

    const form = await amend();
    fireEvent.click(form.getByRole("button", { name: "Save" }));

    expect((await form.findByRole("alert")).textContent).toBe(
      "This entry changed somewhere else. Check it and try again.",
    );
    expect(form.getByLabelText<HTMLInputElement>("Amount").value).toBe("5.00");
    fireEvent.click(form.getByRole("button", { name: "Save" }));
    await closed();
    expect(sent("PUT /expenses/1").at(-1)?.headers.get("If-Match")).toBe('"3"');
  });

  it("closes and says so when it was voided elsewhere", async () => {
    show({
      "PUT /expenses/1": refusal(status.conflict, "entry_voided"),
      "GET /expenses/1": answer(expense("1", { voidedAt: "2026-12-20T12:00:00.000Z", version: 2 })),
    });

    const form = await amend();
    fireEvent.click(form.getByRole("button", { name: "Save" }));

    await closed();
    expect(screen.getByRole("alert").textContent).toBe("This entry was voided somewhere else.");
  });
});

describe("voiding an entry", () => {
  it("asks first, sends the version seen and says so", async () => {
    const { sent, container } = show({
      "GET /entries": [listed([income("2")]), listed([])],
      "PUT /incomes/2/voided": answer(
        income("2", { voidedAt: "2026-12-20T12:00:00.000Z", version: 3 }),
      ),
    });

    await choose("Empresa Ltda", "Void");
    const asked = dialog("Void entry");
    expect(asked.getByText(voidQuestion)).toBeTruthy();
    expect(await violations(container)).toEqual([]);
    expect(sent("PUT /incomes/2/voided")).toHaveLength(0);
    fireEvent.click(asked.getByRole("button", { name: "Void" }));

    await closed();
    expect(sent("PUT /incomes/2/voided").at(-1)?.headers.get("If-Match")).toBe('"2"');
    expect(screen.getByText("Entry voided")).toBeTruthy();
    // The row is gone: the focus is not lost with it.
    await screen.findByRole("heading", { name: "No entries yet" });
    await waitFor(() =>
      expect(document.activeElement).toBe(screen.getByRole("heading", { name: "Entries" })),
    );
  });

  it("changes nothing when cancelled, and gives the focus back", async () => {
    const { sent } = show();

    await choose("Padaria Central", "Void");
    fireEvent.click(dialog("Void entry").getByRole("button", { name: "Cancel" }));

    await closed();
    expect(sent("PUT /expenses/1/voided")).toHaveLength(0);
    expect(document.activeElement?.getAttribute("aria-label")).toBe("Actions for Padaria Central");
  });
});

describe("voiding an entry changed elsewhere", () => {
  it("says when it changed elsewhere, then voids what is there now", async () => {
    const latest = expense("1", { version: 4 });
    const { sent } = show({
      "PUT /expenses/1/voided": [refusal(412, "precondition_failed"), answer(latest)],
      "GET /expenses/1": answer(latest),
    });

    await choose("Padaria Central", "Void");
    const asked = dialog("Void entry");
    fireEvent.click(asked.getByRole("button", { name: "Void" }));
    expect((await asked.findByRole("alert")).textContent).toBe(
      "This entry changed somewhere else. Check it and try again.",
    );
    fireEvent.click(asked.getByRole("button", { name: "Void" }));

    await closed();
    expect(sent("PUT /expenses/1/voided").at(-1)?.headers.get("If-Match")).toBe('"4"');
  });
});
