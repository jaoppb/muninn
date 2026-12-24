import { fireEvent, screen, waitFor } from "@testing-library/preact";
import { describe, expect, it } from "vitest";
import { answer, open, refusal, signedIn } from "./support.tsx";
import { createKey, dialog, listKey, page, press, tag, type, visit } from "./tags-support.tsx";

const conflict = 409;
const restoreKey = "POST /tags/w/unarchive";
const works = tag("w", "Reforma", { archivedAt: "2026-03-10T12:30:05.007Z", version: 2 });

async function createTaken(name: string) {
  const app = visit({
    [listKey]: [page([]), page([works])],
    [createKey]: refusal(conflict, "name_taken"),
    [restoreKey]: { status: 200, body: { ...works, archivedAt: null, version: 3 } },
  });
  const [button] = await screen.findAllByRole("button", { name: "New tag" });
  fireEvent.click(button as HTMLElement);
  type("Name", name);
  press("Create", dialog());
  return app;
}

describe("creating a tag whose name an archived one holds", () => {
  it("offers to restore it, and restoring makes it active again", async () => {
    const { sent } = await createTaken("reforma");
    expect(await screen.findByText("An archived tag has this name.")).toBeTruthy();

    press("Restore it", dialog());

    await waitFor(() => expect(screen.queryByRole("dialog")).toBeNull());
    expect(screen.getByText("Tag unarchived")).toBeTruthy();
    expect(await sent(restoreKey)[0]?.clone().json()).toEqual({ version: 2 });
  });

  it("drops the offer once the name is changed", async () => {
    await createTaken("Reforma");
    await screen.findByRole("button", { name: "Restore it" });

    type("Name", "Reforma nova");

    await waitFor(() => expect(screen.queryByRole("button", { name: "Restore it" })).toBeNull());
  });
});

describe.each([
  ["places", "place", "New place", "Place unarchived"],
  ["sources", "source", "New source", "Source unarchived"],
])("creating one of the %s whose name an archived one holds", (path, kind, title, done) => {
  it("offers to restore it too", async () => {
    const { sent } = open(`/organize/${path}`, {
      ...signedIn(),
      [`GET /${path}`]: [page([]), page([works])],
      [`POST /${path}`]: refusal(conflict, "name_taken"),
      [`POST /${path}/w/unarchive`]: answer({ ...works, archivedAt: null, version: 3 }),
    });
    const [button] = await screen.findAllByRole("button", { name: title });
    fireEvent.click(button as HTMLElement);
    type("Name", "Reforma");
    press("Create", dialog());
    expect(await screen.findByText(`An archived ${kind} has this name.`)).toBeTruthy();

    press("Restore it", dialog());

    await waitFor(() => expect(screen.queryByRole("dialog")).toBeNull());
    expect(screen.getByText(done)).toBeTruthy();
    expect(sent(`POST /${path}/w/unarchive`)).toHaveLength(1);
  });
});
