import { fireEvent, screen } from "@testing-library/preact";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { EntityPicker } from "../../src/components/organisms/entity-picker.tsx";
import { IconSelect } from "../../src/components/organisms/icon-select.tsx";
import { MultiChoice } from "../../src/components/organisms/multi-choice.tsx";
import { TagPicker } from "../../src/components/organisms/tag-picker.tsx";
import { show, violations } from "./support.tsx";

const hover = "hover:bg-bg-subtle";
const places = [
  { id: "1", name: "Padaria Central" },
  { id: "2", name: "Padaria Norte" },
];
const methods = [
  { value: "pix", label: "Pix", icon: <span /> },
  { value: "ted", label: "TED", icon: <span /> },
];
const inSight: string[] = [];

beforeEach(() => {
  globalThis.localStorage.clear();
  vi.spyOn(navigator, "language", "get").mockReturnValue("en-US");
  inSight.length = 0;
  Element.prototype.scrollIntoView = function (this: Element): void {
    inSight.push(this.textContent ?? "");
  };
});

function placePicker() {
  const view = show(
    <EntityPicker
      kind="place"
      options={places}
      selected={undefined}
      onChange={vi.fn()}
      onCreate={vi.fn()}
    />,
  );
  const input = screen.getByRole<HTMLInputElement>("combobox", { name: "Place" });
  return { input, container: view.container };
}

function arrowOf(container: Element): HTMLButtonElement {
  const arrow = container.querySelector<HTMLButtonElement>("button[aria-hidden=true]");
  if (arrow === null) {
    throw new Error("no arrow");
  }
  return arrow;
}

const expanded = (input: Element): string | null => input.getAttribute("aria-expanded");
const classesOf = (name: string): string =>
  screen.getByRole("option", { name }).getAttribute("class") ?? "";

describe("the arrow of a search field", () => {
  it("opens and closes the list, keeping the focus and the typed text", async () => {
    const { input, container } = placePicker();
    fireEvent.input(input, { target: { value: "pad" } });
    await vi.waitFor(() => expect(expanded(input)).toBe("true"));

    fireEvent.click(arrowOf(container));
    await vi.waitFor(() => expect(expanded(input)).toBe("false"));
    expect(input.value).toBe("pad");
    expect(document.activeElement).toBe(input);

    fireEvent.click(arrowOf(container));
    await vi.waitFor(() => expect(expanded(input)).toBe("true"));
    expect(input.value).toBe("pad");
  });

  it("is not a tab stop and leaves a press on the text opening only", async () => {
    const { input, container } = placePicker();

    fireEvent.click(input);
    await vi.waitFor(() => expect(expanded(input)).toBe("true"));
    fireEvent.click(input);

    expect(expanded(input)).toBe("true");
    expect(arrowOf(container).tabIndex).toBe(-1);
    expect(await violations(container)).toEqual([]);
  });

  it("is drawn on the tag field too", async () => {
    const view = show(
      <TagPicker options={places} selected={[]} onChange={vi.fn()} onCreate={vi.fn()} />,
    );
    const input = screen.getByRole("combobox", { name: "Tags" });

    fireEvent.click(arrowOf(view.container));

    await vi.waitFor(() => expect(expanded(input)).toBe("true"));
  });
});

describe("an option under the pointer or the arrows", () => {
  it("keeps the arrows' option in view, past both ends", async () => {
    const { input } = placePicker();
    fireEvent.click(input);
    await vi.waitFor(() => expect(expanded(input)).toBe("true"));

    fireEvent.keyDown(input, { key: "ArrowUp" });
    await vi.waitFor(() => expect(inSight.at(-1)).toBe("Padaria Norte"));
    fireEvent.keyDown(input, { key: "ArrowDown" });
    await vi.waitFor(() => expect(inSight.at(-1)).toBe("Padaria Central"));
  });

  it("hovers every search option but the one the arrows reached", async () => {
    const { input } = placePicker();
    fireEvent.click(input);
    await vi.waitFor(() => expect(expanded(input)).toBe("true"));

    expect(classesOf("Padaria Central")).not.toContain(hover);
    expect(classesOf("Padaria Norte")).toContain(hover);
  });

  it("marks the chosen option of an icon select, apart from hover and arrows", async () => {
    show(<IconSelect label="Method" options={methods} value="ted" onChange={vi.fn()} />);
    fireEvent.click(screen.getByRole("combobox", { name: "Method" }));
    await vi.waitFor(() => expect(screen.getAllByRole("option")).toHaveLength(2));
    const marked = (name: string): boolean =>
      screen.getByRole("option", { name }).querySelector("[data-check]") !== null;

    fireEvent.keyDown(screen.getByRole("combobox", { name: "Method" }), { key: "ArrowUp" });

    await vi.waitFor(() => expect(classesOf("Pix")).not.toContain(hover));
    expect(classesOf("TED")).toContain(hover);
    expect([marked("Pix"), marked("TED")]).toEqual([false, true]);
  });

  it("hovers the whole row of a multiple choice", async () => {
    show(
      <MultiChoice
        label="Account"
        options={[{ value: "a", label: "Itaú" }]}
        selected={[]}
        summary={{ none: "All", several: String }}
        onChange={vi.fn()}
      />,
    );

    fireEvent.click(screen.getByRole("button", { name: "Account: All" }));

    const row = await vi.waitFor(() => screen.getByRole("group", { name: "Account" }));
    expect(row.getAttribute("class")).toContain(`[&_label]:${hover}`);
  });
});
