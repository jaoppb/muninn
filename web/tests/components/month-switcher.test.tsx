import { fireEvent, screen } from "@testing-library/preact";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { MonthSwitcher } from "../../src/components/organisms/month-switcher.tsx";
import { show, violations } from "./support.tsx";

beforeEach(() => {
  globalThis.localStorage.clear();
  vi.spyOn(navigator, "language", "get").mockReturnValue("en-US");
});

const button = (name: string): HTMLButtonElement => screen.getByRole("button", { name });
const press = (name: string): boolean => fireEvent.click(button(name));

describe("the month switcher", () => {
  it("steps a month across the year", () => {
    const onChange = vi.fn();
    show(<MonthSwitcher month="2026-12" onChange={onChange} />);

    press("Next month");

    expect(onChange).toHaveBeenCalledWith("2027-01");
  });

  it("opens a panel to jump to a month of any year", async () => {
    const onChange = vi.fn();
    const view = show(<MonthSwitcher month="2026-12" onChange={onChange} />);

    press("Period: December 2026");
    expect(button("December 2026").getAttribute("aria-pressed")).toBe("true");
    expect(document.activeElement).toBe(button("December 2026"));
    expect(screen.queryByRole("button", { name: "All time" })).toBeNull();
    expect(await violations(view.container)).toEqual([]);
    press("Previous year");
    press("Previous year");
    press("March 2024");

    expect(onChange).toHaveBeenCalledExactlyOnceWith("2024-03");
    expect(screen.queryByRole("dialog")).toBeNull();
  });

  it("moves the focus over the months with the arrows", () => {
    show(<MonthSwitcher month="2026-05" onChange={vi.fn()} />);
    press("Period: May 2026");

    fireEvent.keyDown(document.activeElement as Element, { key: "ArrowDown" });
    fireEvent.keyDown(document.activeElement as Element, { key: "ArrowRight" });

    expect(document.activeElement).toBe(button("September 2026"));
  });

  it("has nowhere to step from a period that is not a month, and offers all of time", () => {
    const onAllTime = vi.fn();
    show(<MonthSwitcher reads="All time" onChange={vi.fn()} onAllTime={onAllTime} />);

    expect(button("Previous month").disabled).toBe(true);
    expect(button("Next month").disabled).toBe(true);
    press("Period: All time");
    press("All time");

    expect(onAllTime).toHaveBeenCalledOnce();
  });
});
