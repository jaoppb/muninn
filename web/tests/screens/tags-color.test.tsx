import { fireEvent, screen, within } from "@testing-library/preact";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { answer, refusal } from "./support.tsx";
import { choose, dialog, groceries, listKey, page, press, visit } from "./tags-support.tsx";

const serverError = 500;

beforeEach(() => {
  globalThis.localStorage.clear();
  vi.spyOn(navigator, "language", "get").mockReturnValue("en-US");
});

describe("changing a tag's color", () => {
  const color = "POST /tags/g/change-color";
  const icon = "POST /tags/g/change-icon";

  it("sends only the color when the icon stays", async () => {
    const changed = { ...groceries, color: "teal", version: 2 };
    const { sent } = visit({ [listKey]: page([groceries]), [color]: answer(changed) });

    await choose("Mercado", "Change icon");
    fireEvent.click(within(dialog()).getByRole("radio", { name: "Teal" }));
    press("Save");

    await screen.findByText("Icon changed");
    expect(await sent(color)[0]?.json()).toEqual({ color: "teal", version: 1 });
    expect(sent(icon)).toHaveLength(0);
  });

  it("changes the icon and then the color at the new version", async () => {
    const redrawn = { ...groceries, icon: "heart", version: 2 };
    const tinted = { ...redrawn, color: "red", version: 3 };
    const { sent } = visit({
      [listKey]: page([groceries]),
      [icon]: answer(redrawn),
      [color]: answer(tinted),
    });

    await choose("Mercado", "Change icon");
    fireEvent.click(within(dialog()).getByRole("radio", { name: "Red" }));
    fireEvent.click(within(dialog()).getByRole("option", { name: "Heart" }));
    press("Save");

    await screen.findByText("Icon changed");
    expect(await sent(color)[0]?.json()).toEqual({ color: "red", version: 2 });
  });

  it("retries only the color after the icon went through", async () => {
    const redrawn = { ...groceries, icon: "heart", version: 2 };
    const tinted = { ...redrawn, color: "red", version: 3 };
    const { sent } = visit({
      [listKey]: page([groceries]),
      [icon]: answer(redrawn),
      [color]: [refusal(serverError, "internal_error"), answer(tinted)],
    });

    await choose("Mercado", "Change icon");
    fireEvent.click(within(dialog()).getByRole("radio", { name: "Red" }));
    fireEvent.click(within(dialog()).getByRole("option", { name: "Heart" }));
    press("Save");
    await screen.findByText("Something went wrong. Try again.");
    press("Save");

    await screen.findByText("Icon changed");
    expect(sent(icon)).toHaveLength(1);
    expect(await sent(color)[1]?.json()).toEqual({ color: "red", version: 2 });
  });
});
