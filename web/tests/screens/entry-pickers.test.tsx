import { fireEvent, screen, waitFor, within } from "@testing-library/preact";
import { beforeEach, describe, expect, it } from "vitest";
import { violations } from "../components/support.tsx";
import {
  add,
  bakery,
  choose,
  fill,
  named,
  page,
  picker,
  ready,
  stocked,
  type,
} from "./entry-support.tsx";
import { answer, refusal, status } from "./support.tsx";

beforeEach(() => {
  localStorage.clear();
});

const offered = (): (string | null)[] =>
  screen.queryAllByRole("option").map((option) => option.textContent);

const shows = (...names: string[]) => waitFor(() => expect(offered()).toEqual(names));

const many = Array.from({ length: 30 }, (_, index) => named(`n${index}`, `Loja ${index}`));
const oldest = named("old", "Armazém Velho");
const archived = {
  ...named("gone", "Feira"),
  archivedAt: "2026-03-10T12:30:05.007Z",
  look: { icon: "cafe", color: null },
};

const newItem = /^New (?<kind>place|source|tag)$/u;
const iconButton = /^Icon:/u;

const creator = () => screen.getByRole("dialog", { name: newItem });

const inCreator = () => within(creator());

const createClosed = () =>
  waitFor(() => expect(screen.queryByRole("dialog", { name: "New place" })).toBeNull());

async function asked(name: string, typed: string): Promise<void> {
  const label = `Create ${name.toLowerCase()} “${typed}”`;
  type(picker(name === "Tag" ? "Tags" : name), typed);
  const option = await screen.findByRole("option", { name: label });
  fireEvent.click(option);
}

const confirm = () => fireEvent.click(inCreator().getByRole("button", { name: "Create" }));

const sentBody = async (request: Request | undefined) =>
  (await request?.clone().json()) as Record<string, unknown>;

describe("searching the entry pickers", () => {
  it("opens with the twenty newest active places", async () => {
    const { sent } = await add({ "GET /places": stocked(...many, oldest) });
    await ready();

    fireEvent.click(picker("Place"));

    await waitFor(() => expect(offered()).toHaveLength(20));
    const url = new URL(sent("GET /places")[0]?.url ?? "");
    expect(url.searchParams.get("limit")).toBe("20");
    expect(url.searchParams.get("archived")).toBe("false");
  });

  it("finds on the server an item older than the ones loaded", async () => {
    const { sent } = await add({ "GET /places": stocked(...many, oldest) });
    await ready();

    type(picker("Place"), "armazem");

    await shows("Armazém Velho", "Create place “armazem”");
    const url = new URL(sent("GET /places").at(-1)?.url ?? "");
    expect(url.searchParams.get("search")).toBe("armazem");
    fireEvent.keyDown(picker("Place"), { key: "Enter" });
    await waitFor(() => expect(picker("Place").value).toBe("Armazém Velho"));
  });

  it("takes an exact name left in the field before the answer arrives", async () => {
    await add({ "GET /places": stocked(...many, oldest) });
    await ready();

    type(picker("Place"), "armazem velho");
    // The field shows what was typed once it has been drawn again.
    await new Promise((drawn) => setTimeout(drawn, 20));
    fireEvent.blur(picker("Place"));

    await waitFor(() => expect(picker("Place").value).toBe("Armazém Velho"));
  });

  it("says when the search failed, offers no creation and tries again", async () => {
    const failing = refusal(status.conflict, "unavailable");
    await add({ "GET /places": [page([bakery]), failing, page([oldest])] });
    await ready();

    type(picker("Place"), "arma");

    expect(await screen.findByRole("alert")).toBeTruthy();
    await shows("Try again");
    expect(await violations(screen.getByRole("dialog"))).toEqual([]);
    fireEvent.keyDown(picker("Place"), { key: "Enter" });
    await shows("Armazém Velho", "Create place “arma”");
  });
});

describe("creating from a picker", () => {
  it("creates nothing until the dialog is confirmed", async () => {
    const { sent } = await add();
    await ready();

    await asked("Place", "Feira");

    expect(inCreator().getByLabelText<HTMLInputElement>("Name").value).toBe("Feira");
    expect(sent("POST /places")).toHaveLength(0);
  });

  it("returns with the new place chosen", async () => {
    const created = answer(named("new", "Feira"), status.created);
    const { sent } = await add({ "POST /places": created });
    await ready();
    await asked("Place", "Feira");

    confirm();

    await createClosed();
    expect(picker("Place").value).toBe("Feira");
    expect(await sentBody(sent("POST /places")[0])).toMatchObject({
      name: "Feira",
      look: { icon: null },
    });
  });

  it("returns with the new tag among the chosen ones", async () => {
    await add({ "POST /tags": answer(named("new", "casa"), status.created) });
    await ready();
    await choose("Tags", "merc");
    await asked("Tag", "casa");

    confirm();

    expect(await screen.findByRole("button", { name: "Remove tag casa" })).toBeTruthy();
    expect(screen.getByRole("button", { name: "Remove tag mercado" })).toBeTruthy();
  });

  it("keeps the previous place when the dialog is cancelled", async () => {
    await add();
    await fill();
    picker("Place").focus();
    await asked("Place", "Feira");

    fireEvent.click(inCreator().getByRole("button", { name: "Cancel" }));

    await createClosed();
    expect(picker("Place").value).toBe("Padaria Central");
    expect(document.activeElement).toBe(picker("Place"));
  });
});

describe("leaving the creation of a picker", () => {
  it("says a name taken by an active item is in use and chooses nothing", async () => {
    await add({ "POST /places": refusal(status.conflict, "name_taken") });
    await ready();
    await asked("Place", "Feira");

    confirm();

    expect(await inCreator().findByText("This name is already in use.")).toBeTruthy();
    expect(inCreator().queryByRole("button", { name: "Restore it" })).toBeNull();
    fireEvent.click(inCreator().getByRole("button", { name: "Cancel" }));
    await createClosed();
    expect(picker("Place").value).toBe("");
  });
});

describe("the icon of a new item", () => {
  it("saves the brand the name suggests", async () => {
    const created = answer(named("new", "Netflix"), status.created);
    const { sent } = await add({ "POST /places": created });
    await ready();
    await asked("Place", "Netflix");

    confirm();

    await createClosed();
    expect(await sentBody(sent("POST /places")[0])).toMatchObject({
      look: { icon: "brand-netflix" },
    });
  });
});

describe("restoring an archived name", () => {
  it("restores the archived item that holds the name, keeping its icon", async () => {
    const { sent } = await add({
      "GET /places": stocked(bakery, archived),
      "POST /places": refusal(status.conflict, "name_taken"),
      "DELETE /places/gone/archived": answer({ ...archived, archivedAt: null, version: 2 }),
    });
    await ready();
    await asked("Place", "Feira");
    confirm();

    const restore = await inCreator().findByRole("button", { name: "Restore it" });
    expect(await violations(creator())).toEqual([]);
    fireEvent.click(restore);

    await createClosed();
    expect(picker("Place").value).toBe("Feira");
    expect(sent("DELETE /places/gone/archived")[0]?.headers.get("If-Match")).toBe('"1"');
    expect(sent("PUT /places/gone/icon")).toHaveLength(0);
  });

  it("applies to the restored item an icon the person picked", async () => {
    const restored = { ...archived, archivedAt: null, version: 2 };
    const { sent } = await add({
      "GET /places": stocked(archived),
      "POST /places": refusal(status.conflict, "name_taken"),
      "DELETE /places/gone/archived": answer(restored),
      "PUT /places/gone/icon": answer({
        ...restored,
        look: { icon: null, color: null },
        version: 3,
      }),
    });
    await ready();
    await asked("Place", "Feira");
    fireEvent.click(inCreator().getByRole("button", { name: iconButton }));
    fireEvent.click(await screen.findByRole("option", { name: "Default" }));
    confirm();

    fireEvent.click(await inCreator().findByRole("button", { name: "Restore it" }));

    await createClosed();
    const change = await sentBody(sent("PUT /places/gone/icon")[0]);
    expect(change).toEqual({ icon: null });
    expect(sent("PUT /places/gone/icon")[0]?.headers.get("If-Match")).toBe('"2"');
  });
});

describe("the tag picker", () => {
  it("searches the server and draws each option with its icon", async () => {
    const travel = { ...named("v", "viagem"), look: { icon: "plane", color: null } };
    const { sent } = await add({ "GET /tags": stocked(...many, travel) });
    await ready();

    type(picker("Tags"), "via");

    await shows("viagem", "Create tag “via”");
    expect(screen.getByRole("option", { name: "viagem" }).querySelector("svg")).toBeTruthy();
    const url = new URL(sent("GET /tags").at(-1)?.url ?? "");
    expect(url.searchParams.get("search")).toBe("via");
  });
});
