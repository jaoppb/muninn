import { fireEvent, screen, waitFor, within } from "@testing-library/preact";
import { beforeEach, describe, expect, it, vi } from "vitest";
import {
  createModules,
  type Importers,
  importers,
  type Modules,
} from "../../src/screens/modules.ts";
import { open, signedIn, signedOut } from "./support.tsx";

beforeEach(() => {
  localStorage.clear();
  vi.spyOn(navigator, "language", "get").mockReturnValue("en-US");
});

const never = <Value,>(): Promise<Value> => new Promise<Value>(() => undefined);
const lost = (): Promise<never> => Promise.reject(new TypeError("not fetched"));

// Fails the first `times` fetches, then fetches.
function failing<Value>(load: () => Promise<Value>, times: number): () => Promise<Value> {
  let left = times;
  return (): Promise<Value> => {
    if (left === 0) {
      return load();
    }
    left -= 1;
    return lost();
  };
}

// The app with some parts replaced, which records when it starts over.
function built(replaced: Partial<Importers>): { modules: Modules; reload: () => void } {
  vi.spyOn(console, "error").mockImplementation(() => undefined);
  const reload = vi.fn<() => void>();
  return { modules: createModules({ ...importers, ...replaced }, reload), reload };
}

const tryAgain = async (): Promise<void> => {
  fireEvent.click(await screen.findByRole("button", { name: "Try again" }));
};

describe("a page on first use", () => {
  it("shows its skeleton until it arrives", async () => {
    const { modules } = built({ month: never });
    open("/", signedIn(), modules);

    // Past the raven of the session: the signed-in frame is up, and the page is not.
    expect(await screen.findAllByRole("link", { name: "Accounts" })).not.toHaveLength(0);
    expect(within(screen.getByRole("main")).getByRole("status").textContent).toBe("Loading…");
  });

  it("is fetched again by Try again", async () => {
    const { modules, reload } = built({ month: failing(importers.month, 1) });
    open("/", signedIn(), modules);

    await screen.findByText("Could not load this page.");
    await tryAgain();

    await waitFor(() => expect(screen.queryByText("Could not load this page.")).toBeNull());
    await screen.findByRole("heading", { name: "Month" });
    expect(reload).not.toHaveBeenCalled();
  });

  it("reloads the app when it fails again", async () => {
    const { modules, reload } = built({ month: lost });
    open("/", signedIn(), modules);

    await tryAgain();

    await waitFor(() => expect(reload).toHaveBeenCalledOnce());
  });
});

describe("the entry dialog on first use", () => {
  const openDialog = async (): Promise<HTMLElement> => {
    const [add] = await screen.findAllByRole("button", { name: "Add" });
    fireEvent.click(add as HTMLElement);
    return screen.findByRole("dialog", { name: "Add entry" });
  };

  it("opens at once and can be closed while it loads", async () => {
    const { modules } = built({ entry: never });
    open("/accounts", signedIn(), modules);

    const dialog = await openDialog();
    expect(within(dialog).getByText("Loading…")).toBeDefined();
    fireEvent.click(within(dialog).getByRole("button", { name: "Close" }));

    await waitFor(() => expect(screen.queryByRole("dialog", { name: "Add entry" })).toBeNull());
  });

  it("says that the form could not be loaded and reloads after a second failure", async () => {
    const { modules, reload } = built({ entry: lost });
    open("/accounts", signedIn(), modules);

    const dialog = await openDialog();
    await within(dialog).findByText("Could not load the form. Check your connection.");
    await tryAgain();

    await waitFor(() => expect(reload).toHaveBeenCalledOnce());
  });
});

describe("a signed-out screen on first use", () => {
  it("shows the raven until it arrives", async () => {
    const { modules } = built({ signIn: never });
    const { container } = open("/sign-in", signedOut(), modules);

    await waitFor(() =>
      expect(container.querySelector("main output")?.textContent).toBe("Loading…"),
    );
  });

  it("is fetched again by Try again", async () => {
    const { modules } = built({ signIn: failing(importers.signIn, 1) });
    open("/sign-in", signedOut(), modules);

    await screen.findByText("Could not load this page.");
    await tryAgain();

    const heading = await screen.findByRole("heading", { name: "Sign in to Muninn" });
    expect(heading).toBeDefined();
  });
});
