import { fireEvent, screen, waitFor } from "@testing-library/preact";
import { beforeEach, describe, expect, it } from "vitest";
import { violations } from "../components/support.tsx";
import { account, dialog, listKey, main, page, press, type, visit } from "./accounts-support.tsx";
import { answer, refusal } from "./support.tsx";

const invalid = 422;
const branded = { ...main, look: { icon: "brand-nubank", color: null } };

beforeEach(() => {
  localStorage.clear();
});

async function choose(name: string, action: string, label = `Actions for ${name}`): Promise<void> {
  fireEvent.click(await screen.findByRole("button", { name: label }));
  fireEvent.click(screen.getByRole("menuitem", { name: action }));
}

describe("renaming an account", () => {
  const key = "PUT /accounts/a/name";

  it("sends the name and the version seen, then says so", async () => {
    const renamed = account("a", "Principal", { version: 2, icon: "brand-nubank" });
    const { sent } = visit({ [listKey]: page([branded]), [key]: answer(renamed) });

    await choose("Conta corrente", "Rename");
    expect(await violations(dialog())).toEqual([]);
    type("Name", "Principal");
    press("Save");

    await screen.findByText("Account renamed");
    expect(screen.queryByRole("dialog")).toBeNull();
    expect(screen.getByRole("heading", { level: 3 }).textContent).toBe("Principal");
    expect(await sent(key)[0]?.json()).toEqual({ name: "Principal" });
    expect(sent(key)[0]?.headers.get("If-Match")).toBe('"1"');
  });

  it("asks for a name before asking the server", async () => {
    const { sent } = visit({ [listKey]: page([branded]) });

    await choose("Conta corrente", "Rename");
    type("Name", "  ");
    press("Save");

    expect(await screen.findByText("Enter a name.")).toBeTruthy();
    expect(sent(key)).toEqual([]);
  });

  it("reads the list again when the account changed elsewhere, so a repeat works", async () => {
    const elsewhere = account("a", "Outra", { version: 4, icon: "brand-nubank" });
    const { sent } = visit({
      [listKey]: [page([branded]), page([elsewhere])],
      [key]: [refusal(412, "precondition_failed"), answer(elsewhere)],
    });

    await choose("Conta corrente", "Rename");
    type("Name", "Principal");
    press("Save");
    await screen.findByText("This account changed somewhere else. Check it and try again.");
    expect(screen.getByLabelText<HTMLInputElement>("Name").value).toBe("Principal");
    press("Save");

    await screen.findByText("Account renamed");
    expect(sent(key)[1]?.headers.get("If-Match")).toBe('"4"');
  });
});

describe("archiving an account", () => {
  const key = "PUT /accounts/a/archived";

  it("asks first, moves the card and keeps the focus on the page", async () => {
    const archived = account("a", "Conta corrente", {
      archivedAt: "2026-03-10T12:30:05.007Z",
      version: 2,
    });
    const { sent } = visit({ [listKey]: page([main]), [key]: answer(archived) });

    await choose("Conta corrente", "Archive");
    expect(dialog().textContent).toContain("Archive Conta corrente?");
    expect(await violations(dialog())).toEqual([]);
    press("Archive", dialog());

    await screen.findByText("Account archived");
    expect(screen.queryByRole("dialog")).toBeNull();
    expect(screen.getByRole("heading", { name: "Archived" })).toBeTruthy();
    expect(sent(key)[0]?.headers.get("If-Match")).toBe('"1"');
    expect(await sent(key)[0]?.text()).toBe("");
    await waitFor(() =>
      expect(document.activeElement).toBe(screen.getByRole("heading", { level: 1 })),
    );
  });

  it("says why when it was archived elsewhere and shows it so", async () => {
    const archived = account("a", "Conta corrente", {
      archivedAt: "2026-03-10T12:30:05.007Z",
      version: 2,
    });
    visit({
      [listKey]: [page([main]), page([archived])],
      [key]: refusal(invalid, "account_archived"),
    });

    await choose("Conta corrente", "Archive");
    press("Archive", dialog());

    await screen.findByText("This account is archived.");
    expect(screen.getByRole("heading", { name: "Archived", hidden: true })).toBeTruthy();
    press("Cancel");
    expect(screen.queryByRole("dialog")).toBeNull();
  });

  it("speaks Portuguese", async () => {
    localStorage.setItem("muninn.preferences", JSON.stringify({ locale: "pt-BR" }));
    const archived = account("a", "Conta corrente", { archivedAt: "2026-03-10T12:30:05.007Z" });
    visit({ [listKey]: page([main]), [key]: answer(archived) });

    await choose("Conta corrente", "Arquivar", "Ações de Conta corrente");
    press("Arquivar", dialog());

    expect(await screen.findByText("Conta arquivada")).toBeTruthy();
  });
});
