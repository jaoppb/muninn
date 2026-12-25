// How many columns the picker has is up to its width; jsdom has no layout, so each test lays the
// grids out as a browser would report them.
import { fireEvent, screen, within } from "@testing-library/preact";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { IconField } from "../../src/components/organisms/icon-field.tsx";
import { show } from "./support.tsx";

const iconButton = /^Icon:/u;
const picker = (): HTMLElement => screen.getByRole("dialog");
const options = (): HTMLElement[] => within(picker()).getAllByRole("option");
const groupOptions = (name: string): HTMLElement[] =>
  within(within(picker()).getByRole("group", { name })).getAllByRole("option");
const press = (key: string): boolean =>
  fireEvent.keyDown(document.activeElement as Element, { key });

function layOut(columns: number): void {
  for (const grid of picker().querySelectorAll<HTMLElement>("[data-grid]")) {
    grid.style.gridTemplateColumns = Array.from({ length: columns }, () => "40px").join(" ");
  }
}

function openPicker(): void {
  show(
    <IconField
      kind="place"
      name="Padaria"
      value={undefined}
      onChange={vi.fn()}
      color={null}
      onColor={vi.fn()}
    />,
  );
  fireEvent.click(screen.getByRole("button", { name: iconButton }));
}

beforeEach(() => {
  globalThis.localStorage.clear();
  vi.spyOn(navigator, "language", "get").mockReturnValue("en-US");
});

describe("up and down in the icon grid", () => {
  it.each([6, 7, 9])("moves to the option below and above with %i columns", (columns) => {
    openPicker();
    layOut(columns);
    const shops = groupOptions("Shops and places");
    shops[1]?.focus();

    press("ArrowDown");
    expect(document.activeElement).toBe(shops[1 + columns]);
    press("ArrowUp");
    expect(document.activeElement).toBe(shops[1]);
  });

  it("reaches the last option of a shorter row, then the next group", () => {
    openPicker();
    layOut(9);
    const shops = groupOptions("Shops and places");
    const next = options()[options().indexOf(shops.at(-1) as HTMLElement) + 1];
    const lastRow = Math.floor((shops.length - 1) / 9) * 9;
    shops[lastRow - 1]?.focus();

    press("ArrowDown");
    expect(document.activeElement).toBe(shops.at(-1));
    press("ArrowDown");
    expect(next).toBeDefined();
    expect(groupOptions("Shops and places")).not.toContain(document.activeElement);
  });

  it("moves between Default and the few options a search leaves", () => {
    openPicker();
    fireEvent.input(within(picker()).getByRole("textbox"), { target: { value: "bank" } });
    layOut(9);
    const [fallback, first] = options();
    fallback?.focus();

    press("ArrowDown");
    expect(document.activeElement).toBe(first);
    press("ArrowUp");
    expect(document.activeElement).toBe(fallback);
  });
});
