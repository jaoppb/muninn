import { fireEvent, screen, waitFor } from "@testing-library/preact";
import { beforeEach, describe, expect, it } from "vitest";
import { account, bank, openKey, pickBank } from "./accounts-support.tsx";
import { add, choose, field, fill, page, picker, press, ready, type } from "./entry-support.tsx";
import { answer, status } from "./support.tsx";

beforeEach(() => {
  localStorage.clear();
});

const closed = () => waitFor(() => expect(screen.queryByRole("dialog")).toBeNull());

const sentBody = async (request: Request | undefined) =>
  (await request?.clone().json()) as { id: string; name: string };

describe("switching between expense and income", () => {
  it("keeps what both have and each its own counterparty", async () => {
    const { sent } = await add();
    await fill("8500");
    await choose("Tags", "merc");
    fireEvent.click(screen.getByRole("radio", { name: "Income" }));
    expect(field("Amount").value).toBe("8500");
    await choose("Source", "empresa");
    fireEvent.click(screen.getByRole("radio", { name: "Expense" }));
    expect(picker("Place").value).toBe("Padaria Central");
    fireEvent.click(screen.getByRole("radio", { name: "Income" }));

    press("Save");

    await closed();
    const body = await sentBody(sent("POST /incomes")[0]);
    expect(body).toMatchObject({ sourceId: "s", tagIds: ["t"] });
    expect(body).not.toHaveProperty("placeId");
    expect(screen.getByText("Income saved")).toBeTruthy();
    expect(sent("POST /expenses")).toHaveLength(0);
  });
});

describe("with no open account", () => {
  it("opens one first and comes back to the form", async () => {
    const opened = account("new", "Carteira");
    const old = page([account("z", "Old", { archivedAt: "2026-03-10T12:30:05.007Z" })]);
    await add({
      // The page behind reads first, then the form.
      "GET /accounts": [old, old, page([opened])],
      "GET /banks": page([bank("n1", "Cash")]),
      [openKey]: answer(opened, status.created),
    });
    expect(await screen.findByRole("heading", { name: "Open an account first" })).toBeTruthy();

    press("Open account");
    await screen.findByRole("dialog", { name: "Open account" });
    type(field("Name"), "Carteira");
    await pickBank("Cash");
    press("Open account");

    await screen.findByRole("dialog", { name: "Add entry" });
    await ready();
    expect(field("Paid with").value).toBe("new");
    expect(document.activeElement).toBe(field("Amount"));
  });
});
