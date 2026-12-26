import { fireEvent, screen, within } from "@testing-library/preact";
import type { VNode } from "preact";
import { useState } from "preact/hooks";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { IconField } from "../../src/components/organisms/icon-field.tsx";
import { iconOf, type Picked } from "../../src/components/shared/brand-aliases.ts";
import type { ColorKey } from "../../src/components/shared/color-catalogue.ts";
import type { ItemKind } from "../../src/components/shared/icon-catalogue.ts";
import { show, store, violations } from "./support.tsx";

const chosen: Picked[] = [];

function Form(props: { kind?: ItemKind; name?: string; value?: Picked }): VNode {
  const { kind = "place", name = "Padaria" } = props;
  const [value, setValue] = useState<Picked>(props.value);
  const [color, setColor] = useState<ColorKey | null>(null);
  const change = (next: Picked): void => {
    chosen.push(next);
    setValue(next);
  };
  return (
    <>
      <IconField
        kind={kind}
        name={name}
        value={value}
        onChange={change}
        color={color}
        onColor={setColor}
      />
      <output>{iconOf(value, name) ?? "none"}</output>
    </>
  );
}

const fieldName = /^Icon:|^Ícone:/u;
const field = (): HTMLElement => screen.getByRole("button", { name: fieldName });
const picker = (): HTMLElement => screen.getByRole("dialog");
const option = (name: string): HTMLElement => within(picker()).getByRole("option", { name });
const names = (): (string | null)[] =>
  within(picker())
    .getAllByRole("option")
    .map((each) => each.getAttribute("aria-label") ?? each.textContent);
const groups = (): (string | null)[] =>
  within(picker())
    .getAllByRole("group")
    .map((each) => each.getAttribute("aria-label"))
    // The swatches are a fieldset named by its legend, not by a label.
    .filter((label) => label !== null && label !== "Default");
const result = (): string | null => within(picker()).getByRole("status").textContent;
const press = (key: string): boolean =>
  fireEvent.keyDown(document.activeElement as Element, { key });
const search = (text: string): void => {
  fireEvent.input(within(picker()).getByRole("textbox"), { target: { value: text } });
};

function openPicker(node: VNode = <Form />): void {
  show(node);
  field().focus();
  fireEvent.click(field());
}

beforeEach(() => {
  chosen.length = 0;
  globalThis.localStorage.clear();
  vi.spyOn(navigator, "language", "get").mockReturnValue("en-US");
});

describe("the icon picker", () => {
  it("opens on the search field with Default selected", async () => {
    openPicker();

    expect(document.activeElement).toBe(within(picker()).getByRole("textbox"));
    expect(option("Default").getAttribute("aria-selected")).toBe("true");
    expect(await violations(document.body)).toEqual([]);
  });

  it("marks the selection with a check and not colour alone", () => {
    openPicker(<Form value="bakery" />);

    expect(option("Bakery").getAttribute("aria-selected")).toBe("true");
    expect(option("Bakery").querySelector("[data-check]")).not.toBeNull();
    expect(option("Café").querySelector("[data-check]")).toBeNull();
  });

  it.each([
    ["place", "Shops and places"],
    ["account", "Money and banks"],
    ["card", "Money and banks"],
    ["source", "People and payers"],
    ["tag", "General"],
  ] as const)("lists the group of a %s first", (kind, group) => {
    openPicker(<Form kind={kind} />);

    expect(groups()[0]).toBe(group);
    expect(groups()).toHaveLength(5);
  });
});

describe("searching the icons", () => {
  it("finds by name or search word, ignoring case and accents", () => {
    store.save({ locale: "pt-BR" });
    openPicker();

    search("PAO");

    expect(names()).toContain("Padaria");
    expect(names()).not.toContain("Banco");
    expect(names()[0]).toBe("Padrão");
  });

  it("says when nothing matches, still offering Default", () => {
    openPicker();

    search("xyzzy");

    expect(names()).toEqual(["Default"]);
    expect(result()).toBe("No icons found.");
  });
});

describe("the keyboard in the icon picker", () => {
  it("is one tab stop, on the selected icon", () => {
    openPicker(<Form value="bakery" />);

    const stops = within(picker())
      .getAllByRole("option")
      .filter((each) => each.tabIndex === 0);

    expect(stops).toEqual([option("Bakery")]);
  });

  it("moves with the arrows without choosing", () => {
    openPicker();
    // jsdom lays nothing out: seven columns, as the popover holds.
    for (const grid of picker().querySelectorAll<HTMLElement>("[data-grid]")) {
      grid.style.gridTemplateColumns = "40px ".repeat(7).trim();
    }
    option("Default").focus();

    press("ArrowDown");
    expect(document.activeElement).toBe(option("Shop"));
    press("ArrowRight");
    expect(document.activeElement).toBe(option("Supermarket"));
    press("ArrowDown");
    expect(document.activeElement).toBe(option("Fuel"));
    press("ArrowUp");
    press("ArrowLeft");
    expect(document.activeElement).toBe(option("Shop"));
    expect(chosen).toEqual([]);
  });

  it("closes on a choice and gives the focus back", () => {
    openPicker();

    fireEvent.click(option("Bakery"));

    expect(chosen).toEqual(["bakery"]);
    expect(screen.queryByRole("dialog")).toBeNull();
    expect(document.activeElement).toBe(field());
    expect(field().getAttribute("aria-label")).toBe("Icon: Bakery");
  });

  it("closes without a change on Escape", () => {
    openPicker();

    fireEvent(picker(), new Event("cancel", { cancelable: true }));

    expect(screen.queryByRole("dialog")).toBeNull();
    expect(chosen).toEqual([]);
    expect(document.activeElement).toBe(field());
  });
});

describe("the brand suggestion in the picker", () => {
  it("preselects the brand of the name as a suggestion", () => {
    openPicker(<Form name="Nubank" />);

    expect(document.querySelector("output")?.textContent).toBe("brand-nubank");
    expect(groups().slice(0, 2)).toEqual(["Suggested", "Brands"]);
    expect(option("Nubank").getAttribute("aria-selected")).toBe("true");
    expect(within(picker()).getAllByRole("option", { name: "Nubank" })).toHaveLength(1);
  });

  it("keeps Default once it is chosen over a suggestion", () => {
    openPicker(<Form name="Nubank" />);

    fireEvent.click(option("Default"));

    expect(document.querySelector("output")?.textContent).toBe("none");
  });

  it("never replaces a chosen icon with a suggestion", () => {
    openPicker(<Form name="Nubank" value="bakery" />);

    expect(option("Bakery").getAttribute("aria-selected")).toBe("true");
    expect(option("Nubank").getAttribute("aria-selected")).toBe("false");
  });
});

const swatches = (): HTMLElement => within(picker()).getByRole("group", { name: "Colour" });
const swatch = (name: string): HTMLInputElement => within(swatches()).getByRole("radio", { name });

describe("the color swatches of the picker", () => {
  it("offers no color and the eight tints, the current one checked", async () => {
    openPicker();

    const offered = within(swatches()).getAllByRole("radio");

    expect(offered.map((each) => each.getAttribute("aria-label"))).toEqual([
      "No colour",
      "Red",
      "Orange",
      "Amber",
      "Green",
      "Teal",
      "Blue",
      "Purple",
      "Pink",
    ]);
    expect(swatch("No colour").checked).toBe(true);
    expect(await violations(document.body)).toEqual([]);
  });

  it("marks the choice with a check and stays open", () => {
    openPicker();

    fireEvent.click(swatch("Teal"));

    expect(swatch("Teal").checked).toBe(true);
    expect(swatch("Teal").parentElement?.querySelector("[data-check]")).not.toBeNull();
    expect(swatch("Red").parentElement?.querySelector("[data-check]")).toBeNull();
    expect(screen.queryByRole("dialog")).not.toBeNull();
    expect(chosen).toEqual([]);
  });
});
