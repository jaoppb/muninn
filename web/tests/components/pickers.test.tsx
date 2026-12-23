import { fireEvent, screen } from "@testing-library/preact";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { EntityPicker } from "../../src/components/organisms/entity-picker.tsx";
import { TagPicker } from "../../src/components/organisms/tag-picker.tsx";
import { show, violations } from "./support.tsx";

const secondOption = /-1$/u;
const places = [
  { id: "1", name: "Pão de Açúcar" },
  { id: "2", name: "Padaria Central" },
];

beforeEach(() => {
  globalThis.localStorage.clear();
  vi.spyOn(navigator, "language", "get").mockReturnValue("en-US");
});

function placePicker(selected?: (typeof places)[number]) {
  const onChange = vi.fn();
  const onCreate = vi.fn();
  const view = show(
    <EntityPicker
      kind="place"
      options={places}
      selected={selected}
      onChange={onChange}
      onCreate={onCreate}
    />,
  );
  const input = screen.getByRole<HTMLInputElement>("combobox", { name: "Place" });
  return { input, onChange, onCreate, container: view.container };
}

function type(input: HTMLElement, value: string): void {
  fireEvent.input(input, { target: { value } });
}

function offered(): (string | null)[] {
  return screen.queryAllByRole("option").map((option) => option.textContent);
}

describe("a place or source picker", () => {
  it("searches ignoring case and accents", async () => {
    const { input } = placePicker();

    type(input, "pao");

    await vi.waitFor(() => expect(offered()).toEqual(["Pão de Açúcar", "Create place “pao”"]));
  });

  it("does not offer to create a name that exists", async () => {
    const { input } = placePicker();

    type(input, "PAO DE ACUCAR");

    await vi.waitFor(() => expect(offered()).toEqual(["Pão de Açúcar"]));
  });

  it("is chosen with the arrows and Enter, keeping the focus", async () => {
    const { input, onChange, container } = placePicker();
    type(input, "pa");
    await vi.waitFor(() => expect(input.getAttribute("aria-expanded")).toBe("true"));
    expect(await violations(container)).toEqual([]);

    fireEvent.keyDown(input, { key: "ArrowDown" });
    await vi.waitFor(() =>
      expect(input.getAttribute("aria-activedescendant")).toMatch(secondOption),
    );
    fireEvent.keyDown(input, { key: "Enter" });

    expect(onChange).toHaveBeenCalledWith(places[1]);
  });

  it("creates one by typing its name", async () => {
    const { input, onCreate } = placePicker();
    type(input, " Feira ");
    await vi.waitFor(() => expect(offered()).toEqual(["Create place “Feira”"]));

    fireEvent.keyDown(input, { key: "Enter" });

    expect(onCreate).toHaveBeenCalledWith("Feira");
  });

  it("drops unfinished text on leaving and clears the choice when emptied", async () => {
    const { input, onChange } = placePicker(places[0]);
    type(input, "Pad");
    await vi.waitFor(() => expect(input.value).toBe("Pad"));
    fireEvent.blur(input);
    await vi.waitFor(() => expect(input.value).toBe("Pão de Açúcar"));
    expect(onChange).not.toHaveBeenCalled();

    type(input, "");
    await vi.waitFor(() => expect(input.value).toBe(""));
    fireEvent.blur(input);

    expect(onChange).toHaveBeenCalledWith(undefined);
  });
});

const tags = [
  { id: "1", name: "mercado" },
  { id: "2", name: "viagem" },
];

describe("the tag picker", () => {
  function tagPicker() {
    const onChange = vi.fn();
    const onCreate = vi.fn();
    show(
      <TagPicker
        options={tags}
        selected={tags.slice(0, 1)}
        onChange={onChange}
        onCreate={onCreate}
      />,
    );
    return { input: screen.getByRole("combobox", { name: "Tags" }), onChange, onCreate };
  }

  it("adds a tag without offering the selected ones", async () => {
    const { input, onChange } = tagPicker();
    fireEvent.click(input);
    await vi.waitFor(() => expect(offered()).toEqual(["viagem"]));

    fireEvent.keyDown(input, { key: "Enter" });

    expect(onChange).toHaveBeenCalledWith(tags);
  });

  it("does not create a tag that is already selected", () => {
    const { input, onCreate } = tagPicker();

    type(input, "Mercado");
    fireEvent.keyDown(input, { key: "Enter" });

    expect(offered()).toEqual([]);
    expect(onCreate).not.toHaveBeenCalled();
  });

  it("removes a tag by its button or by Backspace in an empty field", () => {
    const { input, onChange } = tagPicker();

    fireEvent.click(screen.getByRole("button", { name: "Remove tag mercado" }));
    fireEvent.keyDown(input, { key: "Backspace" });

    expect(onChange.mock.calls).toEqual([[[]], [[]]]);
  });
});

describe("the tag picker while disabled", () => {
  it("dims as a whole and keeps a disabled remove button on each tag while disabled", () => {
    const onChange = vi.fn();
    show(
      <TagPicker
        options={tags}
        selected={tags}
        onChange={onChange}
        onCreate={vi.fn()}
        disabled={true}
      />,
    );
    const buttons = tags.map(({ name }) =>
      screen.getByRole<HTMLButtonElement>("button", { name: `Remove tag ${name}` }),
    );

    for (const button of buttons) {
      button.focus();
      button.click();
      expect(button.disabled).toBe(true);
      expect(document.activeElement).not.toBe(button);
    }

    expect(onChange).not.toHaveBeenCalled();
    const label = screen.getByText("Tags", { selector: "label" });
    expect(label.parentElement?.classList.contains("opacity-50")).toBe(true);
  });
});

describe("leaving a place or source picker", () => {
  it("takes the one whose name was typed in full", () => {
    const { input, onChange, onCreate } = placePicker();

    type(input, "  padaria   CENTRAL ");
    fireEvent.blur(input);

    expect(onChange).toHaveBeenCalledWith(places[1]);
    expect(onCreate).not.toHaveBeenCalled();
  });

  it("drops a name typed in part", () => {
    const { input, onChange } = placePicker();

    type(input, "padaria");
    fireEvent.blur(input);

    expect(onChange).not.toHaveBeenCalled();
  });
});
