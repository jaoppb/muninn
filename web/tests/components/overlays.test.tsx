import { fireEvent, screen } from "@testing-library/preact";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { Button } from "../../src/components/atoms/button.tsx";
import { Toast } from "../../src/components/molecules/toast.tsx";
import { ActionMenu } from "../../src/components/organisms/action-menu.tsx";
import { BottomBar } from "../../src/components/organisms/bottom-bar.tsx";
import { Dialog } from "../../src/components/organisms/dialog.tsx";
import { EntryRow } from "../../src/components/organisms/entry-row.tsx";
import { UserMenu } from "../../src/components/organisms/user-menu.tsx";
import type { Entry } from "../../src/components/types.ts";
import { show, store } from "./support.tsx";

const nothing = (): undefined => undefined;
const lifetimeMs = 5000;

beforeEach(() => {
  globalThis.localStorage.clear();
  document.documentElement.removeAttribute("data-theme");
  vi.spyOn(navigator, "language", "get").mockReturnValue("en-US");
});

describe("a loading button", () => {
  it("stays focusable and ignores presses", () => {
    const onClick = vi.fn();
    show(
      <Button loading={true} onClick={onClick}>
        Saving
      </Button>,
    );
    const button = screen.getByRole("button", { name: "Saving" });

    button.focus();
    fireEvent.click(button);

    expect(document.activeElement).toBe(button);
    expect(onClick).not.toHaveBeenCalled();
    expect(button.getAttribute("aria-busy")).toBe("true");
  });
});

describe("a toast", () => {
  async function toast(kind: "success" | "error") {
    vi.useFakeTimers();
    const onDismiss = vi.fn();
    show(<Toast kind={kind} message="Done" onDismiss={onDismiss} />);
    await vi.advanceTimersByTimeAsync(1);
    return onDismiss;
  }

  it("leaves by itself when it reports success", async () => {
    const onDismiss = await toast("success");

    await vi.advanceTimersByTimeAsync(lifetimeMs);

    expect(onDismiss).toHaveBeenCalledTimes(1);
    vi.useRealTimers();
  });

  it("waits while the focus is on it", async () => {
    const onDismiss = await toast("success");
    fireEvent.focusIn(screen.getByRole("button", { name: "Close" }));
    await vi.advanceTimersByTimeAsync(1);

    await vi.advanceTimersByTimeAsync(lifetimeMs * 2);

    expect(onDismiss).not.toHaveBeenCalled();
    vi.useRealTimers();
  });

  it("stays until closed when it reports an error", async () => {
    const onDismiss = await toast("error");
    await vi.advanceTimersByTimeAsync(lifetimeMs * 2);
    expect(onDismiss).not.toHaveBeenCalled();

    fireEvent.click(screen.getByRole("button", { name: "Close" }));

    expect(screen.getByRole("alert").textContent).toBe("Done");
    expect(onDismiss).toHaveBeenCalledTimes(1);
    vi.useRealTimers();
  });
});

describe("a dialog", () => {
  it("is modal, named by its title and closed by asking the caller", async () => {
    const onClose = vi.fn();
    const modal = vi.spyOn(HTMLDialogElement.prototype, "showModal");
    show(
      <Dialog title="Rename account" onClose={onClose}>
        <p>content</p>
      </Dialog>,
    );
    await vi.waitFor(() => expect(modal).toHaveBeenCalled());
    const dialog = screen.getByRole("dialog", { name: "Rename account" });

    fireEvent(dialog, new Event("cancel", { cancelable: true }));
    fireEvent.click(screen.getByRole("button", { name: "Close" }));

    expect(onClose).toHaveBeenCalledTimes(2);
  });
});

describe("the action menu", () => {
  it("is walked with the arrows and left with Escape", async () => {
    const actions = [
      { label: "Rename", onSelect: vi.fn() },
      { label: "Archive", onSelect: vi.fn() },
    ];
    show(<ActionMenu name="Conta corrente" actions={actions} />);
    const more = screen.getByRole("button", { name: "Actions for Conta corrente" });
    more.focus();
    fireEvent.click(more);
    await vi.waitFor(() => expect(document.activeElement?.textContent).toBe("Rename"));

    fireEvent.keyDown(document.activeElement as Element, { key: "ArrowUp" });
    expect(document.activeElement?.textContent).toBe("Archive");
    fireEvent.keyDown(document.activeElement as Element, { key: "Escape" });

    await vi.waitFor(() => expect(screen.queryByRole("menu")).toBeNull());
    expect(document.activeElement).toBe(more);
  });
});

describe("the user menu", () => {
  it("applies and saves the theme, and follows the device again", async () => {
    show(<UserMenu email="ana@example.com" onSignOut={nothing} />);

    fireEvent.click(screen.getByRole("radio", { name: "Dark" }));
    await vi.waitFor(() => expect(document.documentElement.dataset.theme).toBe("dark"));
    expect(store.load()).toEqual({ theme: "dark", owned: [] });
    fireEvent.click(screen.getByRole("radio", { name: "System" }));

    await vi.waitFor(() => expect(document.documentElement.dataset.theme).toBeUndefined());
  });

  it("switches the language of every text and keeps the theme", async () => {
    store.save({ theme: "light" });
    show(<UserMenu email="ana@example.com" onSignOut={nothing} />);

    fireEvent.click(screen.getByRole("radio", { name: "Português" }));

    expect(await screen.findByRole("button", { name: "Sair" })).toBeTruthy();
    expect(store.load()).toEqual({ theme: "light", locale: "pt-BR", owned: [] });
  });

  it("reports that signing out failed", () => {
    show(<UserMenu email="ana@example.com" onSignOut={nothing} signOutFailed={true} />);

    expect(screen.getByRole("alert").textContent).toContain("Could not sign out");
  });
});

describe("the data and navigation", () => {
  it("carries the kind of an entry in its sign and marks a voided one", () => {
    const entry: Entry = {
      kind: "income",
      date: "2026-12-22",
      name: "Empresa Ltda",
      account: "Nubank",
      tags: [],
      amount: { minorUnits: 850_000, currency: "BRL" },
      voided: true,
    };
    show(<EntryRow entry={entry} actions={[]} />);

    const row = screen.getByRole("listitem").textContent;

    expect(row).toContain("+ R$8,500.00");
    expect(row).toContain("Voided");
    expect(row).toContain("12/22 · Nubank");
  });

  it("marks the current section", () => {
    const hrefs = {
      month: "/",
      entries: "/entries",
      accounts: "/accounts",
      cards: "/cards",
      organize: "/organize",
      settings: "/settings",
    };
    show(<BottomBar current="entries" hrefs={hrefs} onAdd={nothing} />);

    const current = screen.getByRole("link", { current: "page" });

    expect(current.textContent).toBe("Entries");
  });
});

// `outline-none` cancels the style of an outline, which the focused item then has to set.
describe("the focused item of an action menu", () => {
  it("is outlined", () => {
    show(<ActionMenu name="Carteira" actions={[{ label: "Void", onSelect: () => undefined }]} />);

    fireEvent.click(screen.getByRole("button"));

    expect(screen.getByRole("menuitem").className).toContain("focus-visible:outline-solid");
  });
});
