import { fireEvent, screen, waitFor, within } from "@testing-library/preact";
import { beforeEach, describe, expect, it } from "vitest";
import { violations } from "../components/support.tsx";
import { answer, refusal, status } from "./support.tsx";
import {
  choose,
  createKey,
  dialog,
  groceries,
  home,
  listKey,
  names,
  page,
  press,
  tag,
  type,
  visit,
  works,
} from "./tags-support.tsx";

const invalid = 422;
const serverError = 500;
const versionSeven = /^.{14}7/u;
// What a new item looks like when nothing is picked.
const plain = { icon: null, color: null };

beforeEach(() => {
  localStorage.clear();
});

async function newTag(name: string): Promise<void> {
  fireEvent.click(await screen.findByRole("button", { name: "New tag" }));
  type("Name", name);
}

function focusedHeading(): Promise<void> {
  return waitFor(() =>
    expect(document.activeElement).toBe(screen.getByRole("heading", { level: 1 })),
  );
}

describe("creating a tag", () => {
  it("sends the name under a new id, then lists it and says so", async () => {
    const made = tag("n", "Bar", { icon: null });
    const { sent } = visit({ [listKey]: page([home]), [createKey]: answer(made, status.created) });

    await newTag("Bar");
    expect(await violations(dialog())).toEqual([]);
    press("Create");

    await screen.findByText("Tag created");
    expect(screen.queryByRole("dialog")).toBeNull();
    expect(names("Tags")).toEqual(["Bar", "Casa"]);
    const id = expect.stringMatching(versionSeven);
    expect(await sent(createKey)[0]?.json()).toEqual({ id, name: "Bar", look: plain });
  });

  it("asks for a name before asking the server", async () => {
    const { sent } = visit({ [listKey]: page([]) });

    await newTag("  ");
    press("Create");

    expect(await screen.findByText("Enter a name.")).toBeTruthy();
    expect(sent(createKey)).toEqual([]);
  });

  it("says on the name that it is already in use", async () => {
    visit({ [listKey]: page([home]), [createKey]: refusal(invalid, "name_taken") });

    await newTag("Casa");
    press("Create");

    await screen.findByText("This name is already in use.");
    expect(screen.getByLabelText("Name").getAttribute("aria-invalid")).toBe("true");
  });

  it("keeps the dialog and its id when the server fails, so a repeat is safe", async () => {
    const made = tag("n", "Bar");
    const { sent } = visit({
      [listKey]: [page([]), page([made])],
      [createKey]: [
        refusal(serverError, "internal_error"),
        refusal(status.conflict, "already_exists"),
      ],
    });

    await newTag("Bar");
    press("Create", dialog());
    await screen.findByText("Something went wrong. Try again.");
    press("Create", dialog());

    await screen.findByText("Tag created");
    expect(names("Tags")).toEqual(["Bar"]);
    const [first, second] = await Promise.all(sent(createKey).map((request) => request.json()));
    expect(second.id).toBe(first.id);
  });
});

describe("the name dialogs", () => {
  it("open on the name field", async () => {
    visit({ [listKey]: page([home]) });

    await choose("Casa", "Rename");

    expect(document.activeElement).toBe(screen.getByLabelText("Name"));
  });

  it("do not submit on Enter in the icon search", async () => {
    visit({ [listKey]: page([home]) });
    await newTag("Bar");
    fireEvent.click(screen.getByRole("button", { name: "Icon: Default" }));

    // A prevented key press submits nothing.
    const passed = fireEvent.keyDown(screen.getByLabelText("Search icons"), { key: "Enter" });

    expect(passed).toBe(false);
  });
});

describe("renaming a tag", () => {
  const key = "PUT /tags/h/name";

  it("sends the name and the version seen, then says so", async () => {
    const renamed = tag("h", "Lar", { version: 2 });
    const { sent } = visit({ [listKey]: page([home]), [key]: answer(renamed) });

    await choose("Casa", "Rename");
    expect(await violations(dialog())).toEqual([]);
    type("Name", "Lar");
    press("Save");

    await screen.findByText("Tag renamed");
    expect(names("Tags")).toEqual(["Lar"]);
    expect(await sent(key)[0]?.json()).toEqual({ name: "Lar" });
    expect(sent(key)[0]?.headers.get("If-Match")).toBe('"1"');
  });

  it("reads the list again when the tag changed elsewhere, so a repeat works", async () => {
    const elsewhere = tag("h", "Outra", { version: 4 });
    const { sent } = visit({
      [listKey]: [page([home]), page([elsewhere])],
      [key]: [refusal(412, "precondition_failed"), answer(elsewhere)],
    });

    await choose("Casa", "Rename");
    type("Name", "Lar");
    press("Save");
    await screen.findByText("This tag changed somewhere else. Check it and try again.");
    press("Save");

    await screen.findByText("Tag renamed");
    expect(await sent(key)[1]?.json()).toEqual({ name: "Lar" });
    expect(sent(key)[1]?.headers.get("If-Match")).toBe('"4"');
  });
});

describe("changing a tag's icon", () => {
  const key = "PUT /tags/g/icon";

  it("sends the icon picked and the version seen", async () => {
    const changed = { ...groceries, look: { icon: "heart", color: null }, version: 2 };
    const { sent } = visit({ [listKey]: page([groceries]), [key]: answer(changed) });

    await choose("Mercado", "Change icon");
    expect(await violations(dialog())).toEqual([]);
    fireEvent.click(within(dialog()).getByRole("option", { name: "Heart" }));
    press("Save");

    await screen.findByText("Icon changed");
    expect(await sent(key)[0]?.json()).toEqual({ icon: "heart" });
    expect(sent(key)[0]?.headers.get("If-Match")).toBe('"1"');
  });

  it("sends null for Default", async () => {
    const changed = { ...groceries, look: { icon: null, color: null }, version: 2 };
    const { sent } = visit({ [listKey]: page([groceries]), [key]: answer(changed) });

    await choose("Mercado", "Change icon");
    fireEvent.click(within(dialog()).getByRole("option", { name: "Default" }));
    press("Save");

    await screen.findByText("Icon changed");
    expect(await sent(key)[0]?.json()).toEqual({ icon: null });
    expect(sent(key)[0]?.headers.get("If-Match")).toBe('"1"');
  });

  it("preselects the brand a tag without an icon is named after", async () => {
    const bare = tag("s", "Spotify");
    const changed = { ...bare, look: { icon: "brand-spotify", color: null }, version: 2 };
    const { sent } = visit({
      [listKey]: page([bare]),
      "PUT /tags/s/icon": answer(changed),
    });

    await choose("Spotify", "Change icon");
    press("Save");

    await screen.findByText("Icon changed");
    const body = await sent("PUT /tags/s/icon")[0]?.json();
    expect(body).toEqual({ icon: "brand-spotify" });
    expect(sent("PUT /tags/s/icon")[0]?.headers.get("If-Match")).toBe('"1"');
  });

  it("says why when the server refuses it", async () => {
    visit({ [listKey]: page([groceries]), [key]: refusal(serverError, "internal_error") });

    await choose("Mercado", "Change icon");
    press("Save");

    expect(await screen.findByText("Something went wrong. Try again.")).toBeTruthy();
    expect(dialog()).toBeTruthy();
  });
});

describe("archiving and unarchiving a tag", () => {
  it("archives at once, moves the row and keeps the focus on the page", async () => {
    const archived = { ...home, archivedAt: "2026-03-10T12:30:05.007Z", version: 2 };
    const { sent } = visit({
      [listKey]: page([home, groceries]),
      "PUT /tags/h/archived": answer(archived),
    });

    await choose("Casa", "Archive");

    await screen.findByText("Tag archived");
    expect(screen.queryByRole("dialog")).toBeNull();
    expect(names("Archived")).toEqual(["Casa"]);
    expect(sent("PUT /tags/h/archived")[0]?.headers.get("If-Match")).toBe('"1"');
    await focusedHeading();
  });

  it("unarchives at once", async () => {
    const restored = { ...works, archivedAt: null, version: 3 };
    const { sent } = visit({
      [listKey]: page([works]),
      "DELETE /tags/w/archived": answer(restored),
    });

    await choose("Reforma", "Unarchive");

    await screen.findByText("Tag unarchived");
    expect(names("Tags")).toEqual(["Reforma"]);
    expect(sent("DELETE /tags/w/archived")[0]?.headers.get("If-Match")).toBe('"2"');
  });

  it("offers an archived tag rename, change icon and unarchive", async () => {
    visit({ [listKey]: page([works]) });

    fireEvent.click(await screen.findByRole("button", { name: "Actions for Reforma" }));

    const items = screen.getAllByRole("menuitem").map((item) => item.textContent);
    expect(items).toEqual(["Rename", "Change icon", "Unarchive"]);
  });

  it("says why it failed and reads the list again", async () => {
    const archived = { ...home, archivedAt: "2026-03-10T12:30:05.007Z", version: 2 };
    visit({
      [listKey]: [page([home]), page([archived])],
      "PUT /tags/h/archived": refusal(412, "precondition_failed"),
    });

    await choose("Casa", "Archive");

    const said = await screen.findByText(
      "This tag changed somewhere else. Check it and try again.",
    );
    expect(said.closest('[role="alert"]')).toBeTruthy();
    await screen.findByRole("list", { name: "Archived" });
  });
});
