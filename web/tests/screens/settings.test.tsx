import { fireEvent, screen, waitFor, within } from "@testing-library/preact";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { choose } from "./select-support.ts";
import { answer, open, signedIn } from "./support.tsx";

beforeEach(() => {
  localStorage.clear();
  document.documentElement.removeAttribute("data-theme");
  vi.spyOn(navigator, "language", "get").mockReturnValue("en-US");
});

const device = (): unknown => JSON.parse(localStorage.getItem("muninn.preferences") ?? "{}");
const dark = { chosen: "dark", effective: "dark", version: 1 };

const page = async (): Promise<HTMLElement> => {
  await screen.findByRole("heading", { name: "Settings" });
  return screen.getByRole("main");
};

describe("the settings screen", () => {
  it("keeps the choice of loading pages ahead on this device", async () => {
    open("/settings", signedIn());

    const select = within(await page()).getByLabelText<HTMLButtonElement>("Load pages ahead");
    expect(select.value).toBe("unless-slow");
    choose(select, "Never");

    await waitFor(() => expect(device()).toMatchObject({ prefetch: "never" }));
  });

  it("switches the theme and saves it to the account", async () => {
    const routes = { ...signedIn(), "PUT /preferences/theme": answer(dark) };
    const { sent } = open("/settings", routes);

    fireEvent.click(within(await page()).getByRole("radio", { name: "Dark" }));

    await waitFor(() => expect(sent("PUT /preferences/theme")).toHaveLength(1));
    expect(document.documentElement.getAttribute("data-theme")).toBe("dark");
  });

  it("offers the language and says which choices follow the account", async () => {
    open("/settings", signedIn());

    const main = await page();

    expect(within(main).getByRole("radio", { name: "Português" })).toBeDefined();
    expect(
      within(main).getByText(
        "Language and theme follow your account. Loading pages ahead is set for this device.",
      ),
    ).toBeDefined();
  });

  it("is reached from the sidebar and from the user menu", async () => {
    open("/", signedIn());
    await screen.findByRole("heading", { name: "Month" });

    // The top bar's menu, the one of narrow screens.
    const menu = screen.getByRole("button", { name: "User menu" });
    fireEvent.click(menu);
    const inMenu = within(screen.getByRole("dialog")).getByRole("link", { name: "Settings" });

    expect(inMenu.getAttribute("href")).toBe("/settings");
    const links = screen.getAllByRole("link", { name: "Settings" });
    expect(links.filter((link) => link !== inMenu)).not.toHaveLength(0);
  });
});
