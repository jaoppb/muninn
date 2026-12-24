import { fireEvent, screen, waitFor } from "@testing-library/preact";
import { beforeEach, describe, expect, it } from "vitest";
import { account, openKey } from "./accounts-support.tsx";
import {
  add,
  choose,
  field,
  fill,
  named,
  page,
  picker,
  press,
  ready,
  type,
} from "./entry-support.tsx";
import { answer, refusal, status } from "./support.tsx";

const taken = /already in use/u;

beforeEach(() => {
  localStorage.clear();
});

const closed = () => waitFor(() => expect(screen.queryByRole("dialog")).toBeNull());

const created = (name: string) => answer(named("new", name), status.created);

const sentBody = async (request: Request | undefined) =>
  (await request?.clone().json()) as { id: string; name: string };

describe("creating a name in place", () => {
  it("saves a place and a tag at once and uses them", async () => {
    const { sent } = await add({
      "POST /places": created("Feira"),
      "POST /tags": created("casa"),
    });
    await ready();
    type(field("Amount"), "10");
    await choose("Place", "Feira");
    await choose("Tags", "casa");
    await waitFor(() => expect(picker("Place").value).toBe("Feira"));

    press("Save");

    await closed();
    const [place, tag] = await Promise.all([
      sentBody(sent("POST /places")[0]),
      sentBody(sent("POST /tags")[0]),
    ]);
    expect(place.name).toBe("Feira");
    expect(await sentBody(sent("POST /expenses")[0])).toMatchObject({
      placeId: place.id,
      tagIds: [tag.id],
    });
  });

  it.each([
    ["Place", "POST /places", "Expense"],
    ["Tags", "POST /tags", "Expense"],
    ["Source", "POST /sources", "Income"],
  ])("says where to restore a %s name held by an archived one", async (label, key, kind) => {
    await add({ [key]: refusal(status.conflict, "name_taken") });
    await ready();
    fireEvent.click(screen.getByRole("radio", { name: kind }));

    await choose(label, "Feira");

    const hint = "This name is already in use. If it is archived, unarchive it in Organize.";
    expect(await screen.findByText(hint)).toBeTruthy();
  });

  it("takes the one that already has the name", async () => {
    await add({
      "GET /places": [page([]), page([named("p2", "Feira")])],
      "POST /places": refusal(status.conflict, "name_taken"),
    });
    await ready();

    await choose("Place", "feira");

    await waitFor(() => expect(picker("Place").value).toBe("Feira"));
    expect(screen.queryByText(taken)).toBeNull();
  });
});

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
    const old = page([account("z", "Old", { archived: true })]);
    await add({
      // The page behind reads first, then the form.
      "GET /accounts": [old, old, page([opened])],
      "GET /banks": answer({ items: [{ id: "n1", name: "Cash" }], next: null }),
      [openKey]: answer(opened, status.created),
    });
    expect(await screen.findByRole("heading", { name: "Open an account first" })).toBeTruthy();

    press("Open account");
    await screen.findByRole("dialog", { name: "Open account" });
    type(field("Name"), "Carteira");
    type(field("Institution"), "Cash");
    press("Open account");

    await screen.findByRole("dialog", { name: "Add entry" });
    await ready();
    expect(field("Paid with").value).toBe("new");
    expect(document.activeElement).toBe(field("Amount"));
  });
});
