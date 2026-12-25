import { fireEvent, screen, waitFor, within } from "@testing-library/preact";
import { beforeEach, describe, expect, it } from "vitest";
import { home, kinds, visitor, works } from "./collections-support.tsx";
import { answer, refusal, status } from "./support.tsx";
import { choose, dialog, names, page, press, tag, type } from "./tags-support.tsx";

// What a new item looks like when nothing is picked.
const plain = { icon: null, color: null };

beforeEach(() => {
  localStorage.clear();
});

describe.each(kinds)("changing a $one", (kind) => {
  const { one, many, api } = kind;
  const listKey = `GET ${kind.api}`;
  const visit = visitor(kind);

  it("creates one under a new id", async () => {
    const { sent } = visit({
      [listKey]: page([]),
      [`POST ${api}`]: answer(tag("n", "Bar"), status.created),
    });

    fireEvent.click(await screen.findByRole("button", { name: `New ${one}` }));
    type("Name", "Bar");
    press("Create", dialog());

    await screen.findByText(new RegExp(`^${one} created$`, "iu"));
    expect(names(many)).toEqual(["Bar"]);
    const body = await sent(`POST ${api}`)[0]?.json();
    expect(body).toEqual({ id: expect.any(String), name: "Bar", look: plain });
  });

  it("renames one with the version seen", async () => {
    const key = `PUT ${api}/h/name`;
    const { sent } = visit({
      [listKey]: page([home]),
      [key]: answer(tag("h", "Lar", { version: 2 })),
    });

    await choose("Casa", "Rename");
    expect(screen.getByRole("dialog", { name: `Rename ${one}` })).toBeTruthy();
    type("Name", "Lar");
    press("Save");

    await screen.findByText(new RegExp(`^${one} renamed$`, "iu"));
    expect(await sent(key)[0]?.json()).toEqual({ name: "Lar" });
    expect(sent(key)[0]?.headers.get("If-Match")).toBe('"1"');
  });

  it("changes its icon", async () => {
    const key = `PUT ${api}/h/icon`;
    const { sent } = visit({
      [listKey]: page([home]),
      [key]: answer(tag("h", "Casa", { icon: "heart", version: 2 })),
    });

    await choose("Casa", "Change icon");
    fireEvent.click(within(dialog()).getByRole("option", { name: "Heart" }));
    press("Save");

    await screen.findByText("Icon changed");
    expect(await sent(key)[0]?.json()).toEqual({ icon: "heart" });
    expect(sent(key)[0]?.headers.get("If-Match")).toBe('"1"');
  });
});

describe.each(kinds)("archiving a $one", (kind) => {
  const { one, many, api } = kind;
  const listKey = `GET ${kind.api}`;
  const visit = visitor(kind);

  it("archives at once", async () => {
    const key = `PUT ${api}/h/archived`;
    const { sent } = visit({
      [listKey]: page([home]),
      [key]: answer(tag("h", "Casa", { archivedAt: "2026-03-10T12:30:05.007Z", version: 2 })),
    });

    await choose("Casa", "Archive");

    await screen.findByText(new RegExp(`^${one} archived$`, "iu"));
    expect(names("Archived")).toEqual(["Casa"]);
    expect(sent(key)[0]?.headers.get("If-Match")).toBe('"1"');
  });

  it("unarchives at once", async () => {
    const key = `DELETE ${api}/w/archived`;
    const { sent } = visit({
      [listKey]: page([works]),
      [key]: answer(tag("w", "Reforma", { version: 3 })),
    });

    await choose("Reforma", "Unarchive");

    await screen.findByText(new RegExp(`^${one} unarchived$`, "iu"));
    expect(names(many)).toEqual(["Reforma"]);
    expect(sent(key)[0]?.headers.get("If-Match")).toBe('"2"');
  });

  it.each([`${one}_already_archived`, "precondition_failed"])(
    "reads the list again when the server answers %s",
    async (code) => {
      const { sent } = visit({
        [listKey]: [
          page([home]),
          page([tag("h", "Casa", { archivedAt: "2026-03-10T12:30:05.007Z", version: 2 })]),
        ],
        [`PUT ${api}/h/archived`]: refusal(
          code === "precondition_failed" ? 412 : status.conflict,
          code,
        ),
      });

      await choose("Casa", "Archive");

      await waitFor(() => expect(names("Archived")).toEqual(["Casa"]));
      expect(sent(listKey)).toHaveLength(2);
    },
  );
});
