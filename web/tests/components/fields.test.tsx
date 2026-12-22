import { fireEvent, screen } from "@testing-library/preact";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { DateField } from "../../src/components/molecules/date-field.tsx";
import { Field } from "../../src/components/molecules/field.tsx";
import { MoneyInput } from "../../src/components/molecules/money-input.tsx";
import { SegmentedToggle } from "../../src/components/molecules/segmented-toggle.tsx";
import { Select } from "../../src/components/molecules/select.tsx";
import { show, store } from "./support.tsx";

const nothing = (): undefined => undefined;

beforeEach(() => {
  globalThis.localStorage.clear();
  vi.spyOn(navigator, "language", "get").mockReturnValue("en-US");
});

describe("a field", () => {
  it("is named by its label and described by its error", () => {
    show(<Field label="Email" value="" onChange={nothing} error="Enter your email." />);

    const input = screen.getByRole("textbox", { name: "Email" });

    expect(input.getAttribute("aria-invalid")).toBe("true");
    const note = document.querySelector(`#${input.getAttribute("aria-describedby")}`);
    expect(note?.textContent).toBe("Enter your email.");
  });

  it("shows help under a setup token until there is an error", () => {
    show(<Field label="Setup token" value="" onChange={nothing} help="Printed at start." />);

    expect(screen.getByText("Printed at start.")).toBeTruthy();
    expect(screen.getByRole("textbox").getAttribute("aria-invalid")).toBe("false");
  });
});

describe("the money input", () => {
  function amount(onChange = vi.fn()) {
    show(<MoneyInput label="Amount" currency="BRL" value={undefined} onChange={onChange} />);
    return { input: screen.getByRole<HTMLInputElement>("textbox"), onChange };
  }

  it("gives exact minor units and formats on blur", () => {
    const { input, onChange } = amount();

    fireEvent.input(input, { target: { value: "1234.5" } });
    fireEvent.blur(input);

    expect(onChange).toHaveBeenLastCalledWith({ minorUnits: 123_450, currency: "BRL" });
    expect(input.value).toBe("1,234.50");
  });

  it("reads the separators of the language", () => {
    store.save({ locale: "pt-BR" });
    const { input, onChange } = amount();

    fireEvent.input(input, { target: { value: "1.234,56" } });

    expect(onChange).toHaveBeenLastCalledWith({ minorUnits: 123_456, currency: "BRL" });
  });

  it("keeps text that is not an amount", () => {
    const { input, onChange } = amount();

    fireEvent.input(input, { target: { value: "12x" } });
    fireEvent.blur(input);

    expect(onChange).toHaveBeenLastCalledWith(undefined);
    expect(input.value).toBe("12x");
  });

  it("shows a new value from outside and empties when it is withdrawn", async () => {
    const value = { minorUnits: 500, currency: "BRL" };
    const view = show(
      <MoneyInput label="Amount" currency="BRL" value={value} onChange={nothing} />,
    );
    const input = screen.getByRole<HTMLInputElement>("textbox");
    expect(input.value).toBe("5.00");

    view.rerender(
      <MoneyInput label="Amount" currency="BRL" value={undefined} onChange={nothing} />,
    );

    await vi.waitFor(() => expect(input.value).toBe(""));
  });
});

function date(value?: string) {
  const onChange = vi.fn();
  show(<DateField label="Date" value={value} onChange={onChange} />);
  return { input: screen.getByRole<HTMLInputElement>("textbox"), onChange };
}

describe("the date field", () => {
  it.each([
    ["en", "12/22/2026"],
    ["pt-BR", "22/12/2026"],
  ] as const)("reads a date typed in the order of %s", (locale, typed) => {
    store.save({ locale });
    const { input, onChange } = date();

    fireEvent.input(input, { target: { value: typed } });

    expect(onChange).toHaveBeenLastCalledWith("2026-12-22");
  });

  it("refuses a day that does not exist", () => {
    const { input, onChange } = date();

    fireEvent.input(input, { target: { value: "02/30/2026" } });
    fireEvent.blur(input);

    expect(onChange).toHaveBeenLastCalledWith(undefined);
    expect(input.value).toBe("02/30/2026");
  });
});

describe("the calendar", () => {
  it("is picked from with the keyboard alone", async () => {
    const { onChange } = date("2026-12-22");
    const open = screen.getByRole("button", { name: "Open calendar" });
    open.focus();
    fireEvent.click(open);
    await vi.waitFor(() => expect(document.activeElement?.textContent).toBe("22"));

    fireEvent.keyDown(document.activeElement as Element, { key: "ArrowDown" });
    await vi.waitFor(() => expect(document.activeElement?.textContent).toBe("29"));
    // Enter and Space press a focused button natively.
    fireEvent.click(document.activeElement as Element);

    expect(onChange).toHaveBeenLastCalledWith("2026-12-29");
    await vi.waitFor(() => expect(document.activeElement).toBe(open));
  });

  it("starts its weeks on Monday and crosses months with the keyboard", async () => {
    date("2026-12-31");
    fireEvent.click(screen.getByRole("button", { name: "Open calendar" }));

    expect(screen.getAllByRole("columnheader")[0]?.getAttribute("abbr")).toBe("Monday");
    await vi.waitFor(() => expect(document.activeElement?.textContent).toBe("31"));
    fireEvent.keyDown(document.activeElement as Element, { key: "ArrowRight" });

    expect(await screen.findByText("January 2027")).toBeTruthy();
  });

  it("closes the calendar on Escape and gives the focus back", async () => {
    date();
    const open = screen.getByRole("button", { name: "Open calendar" });
    open.focus();
    fireEvent.click(open);
    await vi.waitFor(() => expect(screen.getByRole("dialog")).toBeTruthy());
    await vi.waitFor(() => expect(document.activeElement).not.toBe(open));

    fireEvent.keyDown(document.activeElement as Element, { key: "Escape" });

    await vi.waitFor(() => expect(screen.queryByRole("dialog")).toBeNull());
    expect(document.activeElement).toBe(open);
  });
});

describe("the choices", () => {
  it("offers a select with a placeholder", () => {
    const onChange = vi.fn();
    const options = [{ value: "1", label: "Nubank" }];
    show(<Select label="Account" options={options} value="" onChange={onChange} />);
    const select = screen.getByRole<HTMLSelectElement>("combobox", { name: "Account" });
    expect(select.options[0]?.textContent).toBe("Choose…");

    fireEvent.change(select, { target: { value: "1" } });

    expect(onChange).toHaveBeenCalledWith("1");
  });

  it("toggles between segments as one radio group", () => {
    const onChange = vi.fn();
    const options = [
      { value: "expense", label: "Expense" },
      { value: "income", label: "Income" },
    ];
    show(<SegmentedToggle label="Kind" options={options} value="expense" onChange={onChange} />);

    fireEvent.click(screen.getByRole("radio", { name: "Income" }));

    expect(screen.getByRole("group", { name: "Kind" })).toBeTruthy();
    expect(onChange).toHaveBeenCalledWith("income");
  });
});
