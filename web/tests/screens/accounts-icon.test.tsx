import { fireEvent, screen, within } from "@testing-library/preact";
import { beforeEach, describe, expect, it } from "vitest";
import {
  account,
  listKey,
  page,
  pickIcon,
  press,
  shownIcon,
  type,
  visit,
} from "./accounts-support.tsx";
import { answer, refusal } from "./support.tsx";

const iconKey = "PUT /accounts/a/icon";
const iconField = /^Icon:/u;

beforeEach(() => {
  localStorage.clear();
});

async function choose(name: string, action: string): Promise<void> {
  fireEvent.click(await screen.findByRole("button", { name: `Actions for ${name}` }));
  fireEvent.click(screen.getByRole("menuitem", { name: action }));
}

// A body with the version its request stated.
async function stated(request: Request): Promise<Record<string, unknown>> {
  return { ...(await request.json()), seen: request.headers.get("If-Match") };
}

describe("the icon of an existing account", () => {
  const renameKey = "PUT /accounts/a/name";
  const same = (more: Record<string, unknown> = {}) => account("a", "Conta corrente", more);

  async function saved(before: Record<string, unknown>, act: () => void = () => undefined) {
    const found = visit({
      [listKey]: page([same(before)]),
      [renameKey]: answer(same({ ...before, version: 2 })),
      [iconKey]: answer(same({ version: 3 })),
    });
    await choose("Conta corrente", "Rename");
    act();
    press("Save");
    await screen.findByText("Account renamed");
    return Promise.all(found.sent(iconKey).map(stated));
  }

  it("is changed with the version the rename answered", async () => {
    const bodies = await saved({ icon: "brand-nubank" }, () => pickIcon("Wallet"));

    expect(bodies).toEqual([{ icon: "wallet", seen: '"2"' }]);
  });

  it("is cleared by Default", async () => {
    const bodies = await saved({ icon: "wallet" }, () => pickIcon("Default"));

    expect(bodies).toEqual([{ icon: null, seen: '"2"' }]);
  });

  it("is the brand of the bank when it had none, and saving stores it", async () => {
    const bodies = await saved({}, () => expect(shownIcon()).toBe("brand-nubank"));

    expect(bodies).toEqual([{ icon: "brand-nubank", seen: '"2"' }]);
  });

  it("is kept when already chosen, without another request", async () => {
    const bodies = await saved({ icon: "wallet" }, () => expect(shownIcon()).toBe("wallet"));

    expect(bodies).toEqual([]);
  });

  it("can be saved again after the server refused only the icon", async () => {
    const renamed = account("a", "Principal", { version: 2, icon: "wallet" });
    const { sent } = visit({
      [listKey]: page([same({ icon: "wallet" })]),
      [renameKey]: answer(renamed),
      [iconKey]: [refusal(500, "internal_error"), answer({ ...renamed, icon: null })],
    });
    await choose("Conta corrente", "Rename");
    type("Name", "Principal");
    pickIcon("Default");
    press("Save");
    await screen.findByText("Something went wrong. Try again.");
    press("Save");

    await screen.findByText("Account renamed");
    expect(await sent(iconKey)[1]?.json()).toEqual({ icon: null });
    expect(await sent(renameKey)[1]?.json()).toEqual({ name: "Principal" });
  });
});

describe("the color of an existing account", () => {
  const renameKey = "PUT /accounts/a/name";
  const colorKey = "PUT /accounts/a/color";

  it("is changed with the version the rename answered", async () => {
    const before = account("a", "Conta corrente", { icon: "wallet" });
    const after = account("a", "Conta corrente", { icon: "wallet", version: 2 });
    const { sent } = visit({
      [listKey]: page([before]),
      [renameKey]: answer(after),
      [colorKey]: answer({ ...after, color: "teal", version: 3 }),
    });

    await choose("Conta corrente", "Rename");
    fireEvent.click(screen.getByRole("button", { name: iconField }));
    const picker = screen.getByRole("dialog", { name: "Icon" });
    fireEvent.click(within(picker).getByRole("radio", { name: "Teal" }));
    press("Save");

    await screen.findByText("Account renamed");
    expect(await sent(colorKey)[0]?.json()).toEqual({ color: "teal" });
    expect(sent(colorKey)[0]?.headers.get("If-Match")).toBe('"2"');
    expect(sent(iconKey)).toHaveLength(0);
  });
});
