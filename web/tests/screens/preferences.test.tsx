import { fireEvent, screen, waitFor, within } from "@testing-library/preact";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { answer, open, preferences, type Routes, refusal, session, signedIn } from "./support.tsx";

const menuButton = /User menu|Menu do usuário|ana@example/u;
const preconditionFailed = 412;
const serverError = 500;

beforeEach(() => {
  localStorage.clear();
  document.documentElement.removeAttribute("data-theme");
  vi.spyOn(navigator, "language", "get").mockReturnValue("en-US");
});

const device = (): unknown => JSON.parse(localStorage.getItem("muninn.preferences") ?? "{}");
const onDevice = (kept: object): void =>
  localStorage.setItem("muninn.preferences", JSON.stringify(kept));

const dark = (version: number) => ({ chosen: "dark", effective: "dark", version });
const light = (version: number) => ({ chosen: "light", effective: "light", version });
const chosen = (theme: object) => ({ ...preferences, theme });
const answering = (theme: object): Routes => ({
  "GET /sessions/current": answer({ ...session, preferences: chosen(theme) }),
});

const shown = (): string | null => document.documentElement.getAttribute("data-theme");

async function pickDark(): Promise<void> {
  const [menu] = await screen.findAllByRole("button", { name: menuButton });
  fireEvent.click(menu as HTMLElement);
  fireEvent.click(within(screen.getByRole("dialog")).getByRole("radio", { name: "Dark" }));
}

describe("signing in", () => {
  it("shows what the account chose, over and onto this device", async () => {
    onDevice({ theme: "light" });
    const { sent } = open("/", answering(dark(1)));

    await waitFor(() => expect(shown()).toBe("dark"));
    expect(device()).toMatchObject({ theme: "dark", owned: ["locale", "theme"] });
    expect(sent("PUT /preferences/theme")).toHaveLength(0);
  });

  it("gives an account that never chose what was chosen on this device", async () => {
    onDevice({ theme: "dark" });
    const routes = { ...signedIn(), "PUT /preferences/theme": answer(dark(1)) };
    const { sent } = open("/", routes);

    await waitFor(() => expect(device()).toMatchObject({ owned: ["locale", "theme"] }));
    expect(shown()).toBe("dark");
    const [put] = sent("PUT /preferences/theme");
    expect(put?.headers.get("If-Match")).toBe('"0"');
    expect(await put?.json()).toEqual({ chosen: "dark" });
  });

  it("never gives one account what came from another", async () => {
    onDevice({ theme: "dark", owned: ["theme"] });
    const { sent } = open("/", signedIn());

    await screen.findByRole("heading", { name: "Month" });
    await waitFor(() => expect(shown()).toBeNull());
    expect(sent("PUT /preferences/theme")).toHaveLength(0);
  });
});

describe("switching while signed in", () => {
  it("applies at once and saves to the account", async () => {
    const routes = { ...answering(light(2)), "PUT /preferences/theme": answer(dark(3)) };
    const { sent } = open("/", routes);

    await pickDark();

    await waitFor(() => expect(sent("PUT /preferences/theme")).toHaveLength(1));
    expect(shown()).toBe("dark");
    expect(sent("PUT /preferences/theme")[0]?.headers.get("If-Match")).toBe('"2"');
  });

  it("reads again and repeats once when it changed elsewhere", async () => {
    const stale = refusal(preconditionFailed, "precondition_failed");
    const routes = {
      ...answering(light(2)),
      "PUT /preferences/theme": [stale, answer(dark(6))],
      "GET /preferences": answer(chosen(light(5))),
    };
    const { sent } = open("/", routes);

    await pickDark();

    await waitFor(() => expect(sent("PUT /preferences/theme")).toHaveLength(2));
    expect(sent("PUT /preferences/theme")[1]?.headers.get("If-Match")).toBe('"5"');
    expect(shown()).toBe("dark");
  });

  it("keeps the choice and says why when it cannot be saved", async () => {
    const failed = refusal(serverError, "internal_error");
    open("/", { ...answering(light(2)), "PUT /preferences/theme": failed });

    await pickDark();

    const said = await screen.findByText("Something went wrong. Try again.");
    expect(said.closest("[role=alert], [role=status]")).toBeTruthy();
    expect(shown()).toBe("dark");
  });
});

describe("a change made elsewhere", () => {
  it("is read when an answer names another state of the preferences", async () => {
    const newer = {
      ...answer({ items: [], next: null }),
      headers: { "preferences-version": "0.4.0" },
    };
    const routes = {
      ...answering(light(2)),
      "GET /accounts": newer,
      "GET /preferences": answer(chosen(dark(4))),
    };
    const { sent } = open("/accounts", routes);

    await waitFor(() => expect(shown()).toBe("dark"));
    expect(sent("GET /preferences")).toHaveLength(1);
  });
});
