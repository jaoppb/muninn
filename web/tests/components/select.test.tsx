import { fireEvent, screen } from "@testing-library/preact";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { MultiChoice } from "../../src/components/organisms/multi-choice.tsx";
import { Select } from "../../src/components/organisms/select.tsx";
import { currencyOptions } from "../../src/screens/accounts/currencies.ts";
import { show, store, violations } from "./support.tsx";

const few = [
  { value: "pix", label: "Pix" },
  { value: "cash", label: "Cash" },
  { value: "card", label: "Card" },
];
const many = [
  "Aluguel",
  "Alimentação",
  "Água",
  "Casa",
  "Escola",
  "Lazer",
  "Mercado",
  "Pet",
  "Saúde",
  "Transporte",
  "Viagem",
].map((label) => ({ value: label, label }));

beforeEach(() => {
  globalThis.localStorage.clear();
  vi.spyOn(navigator, "language", "get").mockReturnValue("en-US");
});

function select(options: readonly { value: string; label: string }[], value = "") {
  const onChange = vi.fn();
  const view = show(<Select label="Kind" options={options} value={value} onChange={onChange} />);
  const control = screen.getByRole("combobox", { name: "Kind" });
  return { control, onChange, container: view.container };
}

const names = (): string[] =>
  screen.queryAllByRole("option").map((option) => option.textContent ?? "");
const search = (): HTMLInputElement => screen.getByRole("combobox", { name: "Search" });
const press = (target: Element, key: string): boolean => fireEvent.keyDown(target, { key });
const focused = (): Element => document.activeElement as Element;
const eitherSearch = /^(?:Search|Buscar)$/u;

describe("a short list", () => {
  it("has no search, and no accessibility violations when open", async () => {
    const { control, container } = select(few);

    fireEvent.click(control);

    expect(screen.queryByRole("combobox", { name: "Search" })).toBeNull();
    expect(control.getAttribute("aria-expanded")).toBe("true");
    expect(await violations(container)).toEqual([]);
  });

  it("highlights what is typed on the closed control, changing nothing until picked", () => {
    const { control, onChange } = select(few, "pix");

    press(control, "c");
    press(control, "c");

    expect(onChange).not.toHaveBeenCalled();
    press(control, "Enter");
    expect(onChange).toHaveBeenCalledExactlyOnceWith("card");
  });

  it("is walked with the arrows and closed with Escape, picking nothing", () => {
    const { control, onChange } = select(few, "pix");

    press(control, "ArrowDown");
    press(control, "ArrowDown");
    press(control, "Escape");

    expect(control.getAttribute("aria-expanded")).toBe("false");
    expect(document.activeElement).toBe(control);
    expect(onChange).not.toHaveBeenCalled();
  });
});

describe("a list of more than ten", () => {
  it("is searched ignoring case and accents", async () => {
    const { control, container } = select(many);
    fireEvent.click(control);
    await vi.waitFor(() => expect(document.activeElement).toBe(search()));

    fireEvent.input(search(), { target: { value: "AGUA" } });

    expect(names()).toEqual(["Água"]);
    expect(await violations(container)).toEqual([]);
  });

  it("opens filtered by what is typed on the closed control, picked by Enter", () => {
    const { control, onChange } = select(many);

    press(control, "v");

    expect(search().value).toBe("v");
    expect(names()).toEqual(["Viagem"]);
    press(search(), "Enter");
    expect(onChange).toHaveBeenCalledExactlyOnceWith("Viagem");
    expect(document.activeElement).toBe(control);
  });

  it("says when nothing matches", () => {
    const { control } = select(many);
    fireEvent.click(control);

    fireEvent.input(search(), { target: { value: "zzz" } });

    expect(names()).toEqual([]);
    expect(screen.getByRole("status").textContent).toBe("No results");
  });
});

describe.each([
  { locale: "en" as const, typed: "japanese", found: /^JPY /u },
  { locale: "pt-BR" as const, typed: "iene japones", found: /^JPY /u },
  { locale: "pt-BR" as const, typed: "jpy", found: /^JPY /u },
])("a currency in $locale", ({ locale, typed, found }) => {
  it(`is found by ${typed}`, () => {
    store.save({ locale });
    const options = currencyOptions("BRL", locale);
    show(<Select label="Currency" options={options} value="BRL" onChange={vi.fn()} />);
    fireEvent.click(screen.getByRole("combobox", { name: "Currency" }));

    const field = screen.getByRole("combobox", { name: eitherSearch });

    fireEvent.input(field, { target: { value: typed } });

    expect(names()).toHaveLength(1);
    expect(names()[0]).toMatch(found);
  });
});

describe("a sheet", () => {
  beforeEach(() => {
    vi.stubGlobal("matchMedia", (query: string) => ({
      matches: query.includes("max-width"),
      addEventListener: (): void => undefined,
      removeEventListener: (): void => undefined,
    }));
  });
  afterEach(() => vi.unstubAllGlobals());

  // jsdom has no layout: what keeps the title in sight is that focusing the list scrolls nothing.
  it("focuses a long list without scrolling its title out of sight", () => {
    const focus = vi.spyOn(HTMLElement.prototype, "focus");
    const { control } = select(many);

    fireEvent.click(control);

    const list = screen.getByRole("listbox");
    const call = focus.mock.contexts.indexOf(list);
    expect(focus.mock.calls[call]).toEqual([{ preventScroll: true }]);
    focus.mockRestore();
  });
});

describe("multiple choices", () => {
  it("are searched when more than ten, keeping what was checked", async () => {
    const onChange = vi.fn();
    show(
      <MultiChoice
        label="Tag"
        summary={{ none: "All", several: (count: number): string => `${count} tags` }}
        options={many}
        selected={["Casa"]}
        onChange={onChange}
      />,
    );
    fireEvent.click(screen.getByRole("button", { name: "Tag: Casa" }));
    const field = screen.getByRole("textbox", { name: "Search" });
    await vi.waitFor(() => expect(focused()).toBe(field));

    fireEvent.input(field, { target: { value: "saude" } });
    fireEvent.click(screen.getByRole("checkbox", { name: "Saúde" }));

    expect(screen.queryByRole("checkbox", { name: "Casa" })).toBeNull();
    expect(onChange).toHaveBeenCalledWith(["Casa", "Saúde"]);
  });
});
