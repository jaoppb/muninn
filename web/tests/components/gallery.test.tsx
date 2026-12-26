import { fireEvent, screen } from "@testing-library/preact";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { Gallery } from "../../src/gallery/gallery.tsx";
import type { Locale } from "../../src/i18n/locale.ts";
import { show, store, violations } from "./support.tsx";

const actionsFor = /^Actions for/u;
const locales: Locale[] = ["en", "pt-BR"];

beforeEach(() => {
  globalThis.localStorage.clear();
  vi.spyOn(navigator, "language", "get").mockReturnValue("en-US");
});

describe("every component in every variant", () => {
  it.each(locales)("has no accessibility violations in %s", async (locale) => {
    store.save({ locale });

    const { container } = show(<Gallery />);

    expect(await violations(container)).toEqual([]);
  });

  it("has none with its popups and dialog open", async () => {
    const { container } = show(<Gallery />);

    fireEvent.click(screen.getByRole("button", { name: "Open dialog" }));
    fireEvent.click(screen.getAllByRole("button", { name: "Open calendar" })[0] as HTMLElement);
    fireEvent.click(screen.getAllByRole("button", { name: actionsFor })[0] as HTMLElement);
    fireEvent.click(screen.getByRole("button", { name: "Error toast" }));

    expect(await violations(container)).toEqual([]);
  });

  it("offers nothing that the keyboard cannot reach", () => {
    const { container } = show(<Gallery />);

    // A control hidden from assistive technology only repeats for the pointer what a key does,
    // such as the arrow of a search field.
    const unreachable = [...container.querySelectorAll("button, a, input, select")].filter(
      (element) =>
        element.getAttribute("tabindex") === "-1" && element.getAttribute("aria-hidden") !== "true",
    );

    expect(unreachable).toEqual([]);
  });
});
