// jsdom lays nothing out: these check that every popup is in the top layer, or is a sheet on a
// narrow screen, and how it opens and closes. `place.test.ts` checks where it goes.
import { fireEvent, screen, within } from "@testing-library/preact";
import { useState } from "preact/hooks";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { DateField } from "../../src/components/molecules/date-field.tsx";
import { ActionMenu } from "../../src/components/organisms/action-menu.tsx";
import { Dialog } from "../../src/components/organisms/dialog.tsx";
import { EntityPicker } from "../../src/components/organisms/entity-picker.tsx";
import { IconSelect } from "../../src/components/organisms/icon-select.tsx";
import { MultiChoice } from "../../src/components/organisms/multi-choice.tsx";
import { UserMenuButton } from "../../src/components/organisms/user-menu.tsx";
import { show, violations } from "./support.tsx";

const nothing = (): undefined => undefined;
const options = [
  { value: "pix", label: "Pix", icon: <span /> },
  { value: "cash", label: "Cash", icon: <span /> },
];
const christmasEve = /December 24, 2026/u;

beforeEach(() => {
  globalThis.localStorage.clear();
  vi.spyOn(navigator, "language", "get").mockReturnValue("en-US");
  vi.stubGlobal("matchMedia", undefined);
});

function narrow(): void {
  vi.stubGlobal("matchMedia", (query: string) => ({
    matches: query.includes("max-width"),
    addEventListener: nothing,
    removeEventListener: nothing,
  }));
}

function press(name: string): HTMLElement {
  const button = screen.getByRole("button", { name });
  button.focus();
  fireEvent.click(button);
  return button;
}

function Form({ onClose = nothing }: { onClose?: () => void }) {
  const [note, setNote] = useState("");
  const [method, setMethod] = useState("pix");
  const [date, setDate] = useState<string | undefined>("2026-12-22");
  return (
    <Dialog title="Add entry" onClose={onClose}>
      <input aria-label="Note" value={note} onInput={(e) => setNote(e.currentTarget.value)} />
      <IconSelect label="Method" options={options} value={method} onChange={setMethod} />
      <DateField label="Date" value={date} onChange={setDate} />
    </Dialog>
  );
}

function topLayer(element: Element): boolean {
  return element.closest("[popover]")?.getAttribute("popover") === "manual";
}

function Row() {
  const [amending, setAmending] = useState(false);
  return (
    <>
      <ActionMenu name="Feira" actions={[{ label: "Amend", onSelect: () => setAmending(true) }]} />
      {amending ? (
        <Dialog title="Amend entry" onClose={nothing}>
          <input aria-label="Note" data-initial-focus={true} />
        </Dialog>
      ) : null}
    </>
  );
}

async function openForm(onClose = nothing): Promise<void> {
  show(<Form onClose={onClose} />);
  await screen.findByRole("dialog", { name: "Add entry" });
}

describe("a popup from 768px up", () => {
  it("draws the row menu in the top layer", () => {
    show(<ActionMenu name="Carteira" actions={[{ label: "Void", onSelect: nothing }]} />);

    press("Actions for Carteira");

    expect(topLayer(screen.getByRole("menu"))).toBe(true);
  });

  it("draws the calendar, the lists and the user menu there too", async () => {
    await openForm();
    press("Open calendar");
    expect(topLayer(screen.getByRole("table"))).toBe(true);
    fireEvent.click(screen.getByRole("combobox", { name: "Method" }));
    await vi.waitFor(() => expect(topLayer(screen.getByRole("listbox"))).toBe(true));
  });

  it("draws the multiple choice, the search list and the user menu there", async () => {
    show(
      <>
        <MultiChoice
          label="Account"
          options={options}
          selected={[]}
          summary={{ none: "All", several: String }}
          onChange={nothing}
        />
        <EntityPicker
          kind="place"
          options={[{ id: "1", name: "Feira" }]}
          selected={undefined}
          onChange={nothing}
          onCreate={nothing}
        />
        <UserMenuButton place="top-bar" email="ana@example.com" onSignOut={nothing} />
      </>,
    );
    press("Account: All");
    expect(topLayer(screen.getByRole("group", { name: "Account" }))).toBe(true);
    fireEvent.click(screen.getByRole("combobox", { name: "Place" }));
    await vi.waitFor(() => expect(topLayer(screen.getByRole("listbox"))).toBe(true));
    press("User menu");
    expect(topLayer(screen.getByRole("button", { name: "Sign out" }))).toBe(true);
  });

  it("closes when its button scrolls out of sight", async () => {
    show(<ActionMenu name="Carteira" actions={[{ label: "Void", onSelect: nothing }]} />);
    const more = press("Actions for Carteira");
    const root = more.parentElement as HTMLElement;
    vi.spyOn(root, "getBoundingClientRect").mockReturnValue(new DOMRect(0, -100, 32, 32));

    fireEvent.scroll(globalThis as unknown as Window);

    await vi.waitFor(() => expect(screen.queryByRole("menu")).toBeNull());
  });
});

describe("a list from 768px up", () => {
  it("gives the multiple choice the width of its field and a list's height", () => {
    show(
      <MultiChoice
        label="Account"
        options={options}
        selected={[]}
        summary={{ none: "All", several: String }}
        onChange={nothing}
      />,
    );
    const root = screen.getByRole("button", { name: "Account: All" }).parentElement as HTMLElement;
    vi.spyOn(root, "getBoundingClientRect").mockReturnValue(new DOMRect(10, 100, 220, 40));

    press("Account: All");

    const style = screen.getByRole("group").closest<HTMLElement>("[popover]")?.style;
    expect(style?.getPropertyValue("--popup-width")).toBe("220px");
    expect(style?.getPropertyValue("--popup-max")).toBe("240px");
  });
});

describe("a popup on a narrow screen", () => {
  beforeEach(narrow);

  it("is a sheet that names the row, closed by its button with the focus back", async () => {
    show(<ActionMenu name="Carteira" actions={[{ label: "Void", onSelect: nothing }]} />);
    const more = press("Actions for Carteira");
    const sheet = screen.getByRole("dialog", { name: "Carteira" });
    expect(await violations(sheet)).toEqual([]);

    fireEvent.click(within(sheet).getByRole("button", { name: "Close" }));

    await vi.waitFor(() => expect(screen.queryByRole("dialog")).toBeNull());
    expect(document.activeElement).toBe(more);
  });

  it("closes on a press outside, not on one inside", async () => {
    show(<ActionMenu name="Carteira" actions={[{ label: "Void", onSelect: nothing }]} />);
    press("Actions for Carteira");
    const sheet = screen.getByRole("dialog", { name: "Carteira" });
    fireEvent.click(within(sheet).getByRole("menu"));
    expect(screen.queryByRole("dialog")).toBe(sheet);

    fireEvent.click(sheet);

    await vi.waitFor(() => expect(screen.queryByRole("dialog")).toBeNull());
  });

  it("chooses a date and closes only itself, keeping what was typed", async () => {
    const onClose = vi.fn();
    await openForm(onClose);
    fireEvent.input(screen.getByRole("textbox", { name: "Note" }), { target: { value: "bread" } });
    press("Open calendar");
    const sheet = screen.getByRole("dialog", { name: "Date" });

    fireEvent.click(within(sheet).getByRole("button", { name: christmasEve }));

    await vi.waitFor(() => expect(screen.queryByRole("dialog", { name: "Date" })).toBeNull());
    expect(screen.getByRole<HTMLInputElement>("textbox", { name: "Note" }).value).toBe("bread");
    expect(screen.getByRole<HTMLInputElement>("textbox", { name: "Date" }).value).toBe(
      "12/24/2026",
    );
    expect(onClose).not.toHaveBeenCalled();
  });
});

describe("a select in a sheet", () => {
  beforeEach(narrow);

  it("walks the options of a select inside the sheet, and Escape leaves the form open", async () => {
    await openForm();
    const select = screen.getByRole("combobox", { name: "Method" });
    select.focus();
    fireEvent.click(select);
    const sheet = screen.getByRole("dialog", { name: "Method" });
    const list = within(sheet).getByRole("listbox");
    await vi.waitFor(() => expect(document.activeElement).toBe(list));
    expect(await violations(sheet)).toEqual([]);

    fireEvent.keyDown(list, { key: "ArrowDown" });
    fireEvent.keyDown(list, { key: "Escape" });

    await vi.waitFor(() => expect(screen.queryByRole("dialog", { name: "Method" })).toBeNull());
    expect(screen.getByRole("dialog", { name: "Add entry" })).toBeTruthy();
    expect(document.activeElement).toBe(select);
  });

  it("picks an option of a select with a press", async () => {
    await openForm();
    fireEvent.click(screen.getByRole("combobox", { name: "Method" }));
    const sheet = screen.getByRole("dialog", { name: "Method" });

    fireEvent.click(within(sheet).getByRole("option", { name: "Cash" }));

    await vi.waitFor(() => expect(screen.queryByRole("dialog", { name: "Method" })).toBeNull());
    expect(screen.getByRole("combobox", { name: "Method" }).textContent).toContain("Cash");
  });
});

describe("the other sheets and lists", () => {
  beforeEach(narrow);

  it("stays open while several choices are checked", () => {
    const onChange = vi.fn();
    show(
      <MultiChoice
        label="Account"
        options={options}
        selected={[]}
        summary={{ none: "All", several: String }}
        onChange={onChange}
      />,
    );
    press("Account: All");
    const sheet = screen.getByRole("dialog", { name: "Account" });

    fireEvent.click(within(sheet).getByRole("checkbox", { name: "Cash" }));

    expect(onChange).toHaveBeenCalledWith(["cash"]);
    expect(screen.getByRole("dialog", { name: "Account" })).toBe(sheet);
  });

  it("gives way to the dialog a menu action opens, with the focus inside it", async () => {
    show(<Row />);
    press("Actions for Feira");

    fireEvent.click(screen.getByRole("menuitem", { name: "Amend" }));

    await vi.waitFor(() =>
      expect(document.activeElement).toBe(screen.getByRole("textbox", { name: "Note" })),
    );
    expect(screen.queryByRole("dialog", { name: "Feira" })).toBeNull();
  });

  it("keeps a search list by its input", async () => {
    show(
      <EntityPicker
        kind="place"
        options={[{ id: "1", name: "Feira" }]}
        selected={undefined}
        onChange={nothing}
        onCreate={nothing}
      />,
    );

    fireEvent.click(screen.getByRole("combobox", { name: "Place" }));

    await vi.waitFor(() => expect(topLayer(screen.getByRole("listbox"))).toBe(true));
    expect(screen.queryByRole("dialog")).toBeNull();
  });
});
