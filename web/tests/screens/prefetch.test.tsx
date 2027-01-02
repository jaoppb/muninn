import { screen, waitFor } from "@testing-library/preact";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { mayPrefetch, type Network, type Prefetch } from "../../src/preferences/prefetch.ts";
import { browserStore } from "../../src/preferences/store.ts";
import { createModules, importers } from "../../src/screens/modules.ts";
import { open, signedIn, signedOut } from "./support.tsx";

const fast: Network = { effectiveType: "4g", saveData: false };
const slow: Network = { effectiveType: "3g" };
const saving: Network = { effectiveType: "4g", saveData: true };
const unknown = undefined;

describe("the prefetch preference", () => {
  it.each<[Prefetch, string, Network | undefined, boolean]>([
    ["always", "a slow network", slow, true],
    ["always", "data saver", saving, true],
    ["fast", "a fast network", fast, true],
    ["fast", "data saver", saving, false],
    ["fast", "a slow network", slow, false],
    ["fast", "no network kind", unknown, false],
    ["unless-slow", "a fast network", fast, true],
    ["unless-slow", "no network kind", unknown, true],
    ["unless-slow", "a slow network", slow, false],
    ["unless-slow", "data saver", saving, false],
    ["never", "a fast network", fast, false],
  ])("%s on %s allows fetching ahead: %s", (choice, _, network, allowed) => {
    expect(mayPrefetch(choice, network)).toBe(allowed);
  });

  it("is read back from the device, and a damaged one is ignored", () => {
    localStorage.setItem("muninn.preferences", '{"prefetch":"never"}');
    expect(browserStore(() => localStorage).load().prefetch).toBe("never");

    localStorage.setItem("muninn.preferences", '{"prefetch":"sometimes"}');
    expect(browserStore(() => localStorage).load().prefetch).toBeUndefined();
  });
});

const watched = () => {
  const spies = {
    cards: vi.fn(importers.cards),
    entry: vi.fn(importers.entry),
    signUp: vi.fn(importers.signUp),
  };
  return { spies, modules: createModules({ ...importers, ...spies }) };
};

const onNetwork = (connection: Network): void => {
  Object.defineProperty(navigator, "connection", { configurable: true, value: connection });
};

describe("fetching ahead", () => {
  beforeEach(() => {
    localStorage.clear();
    vi.spyOn(navigator, "language", "get").mockReturnValue("en-US");
    // The browser is idle at once. The stubs stay for the whole file: an effect may still be
    // cancelling after its test ended.
    vi.stubGlobal("requestIdleCallback", (task: () => void): number => {
      task();
      return 1;
    });
    vi.stubGlobal("cancelIdleCallback", () => undefined);
  });

  afterEach(() => {
    Reflect.deleteProperty(navigator, "connection");
  });

  it("fetches the other pages and the entry dialog of a signed-in person", async () => {
    const { spies, modules } = watched();
    open("/", signedIn(), modules);

    await waitFor(() => expect(spies.cards).toHaveBeenCalled());
    expect(spies.entry).toHaveBeenCalled();
    expect(spies.signUp).not.toHaveBeenCalled();
  });

  it.each([
    ["the preference says never", "never", fast],
    ["the network is slow", "unless-slow", slow],
  ])("fetches nothing ahead when %s", async (_, prefetch, network) => {
    localStorage.setItem("muninn.preferences", JSON.stringify({ prefetch }));
    onNetwork(network);
    const { spies, modules } = watched();
    open("/", signedIn(), modules);

    await screen.findByRole("heading", { name: "Month" });

    expect(spies.cards).not.toHaveBeenCalled();
    expect(spies.entry).not.toHaveBeenCalled();
  });

  it("fetches nothing ahead while signed out", async () => {
    const { spies, modules } = watched();
    open("/sign-in", signedOut(), modules);

    await screen.findByRole("heading", { name: "Sign in to Muninn" });

    expect(spies.cards).not.toHaveBeenCalled();
  });
});
