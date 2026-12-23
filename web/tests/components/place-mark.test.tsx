import { cleanup } from "@testing-library/preact";
import { afterEach, describe, expect, it } from "vitest";
import { brandOf } from "../../src/components/atoms/place-brands.ts";
import { PlaceMark } from "../../src/components/atoms/place-mark.tsx";
import { show, violations } from "./support.tsx";

afterEach(cleanup);

describe("the place mark", () => {
  it.each([
    ["Nubank", "nubank"],
    ["  ITAÚ ", "itau"],
    ["Banco  Inter", "inter"],
    ["BB", "banco-do-brasil"],
    ["bradesco", "bradesco"],
    ["Flash", "flash"],
    ["Netflix", "netflix"],
    ["Spotify", "spotify"],
    ["iCloud", "icloud"],
  ])("gives %s its logo", (name, logo) => {
    expect(brandOf(name)).toBe(logo);
  });

  it.each(["Internet fibra", "Nubank conta PJ", "Padaria Central", ""])(
    "gives %j no logo",
    (name) => {
      expect(brandOf(name)).toBeUndefined();
    },
  );

  it("shows the first letter of an unknown name, hidden from assistive technology", async () => {
    const { container } = show(<PlaceMark name="  padaria Central" />);

    const mark = container.querySelector("[data-mark='letter']");
    expect(mark?.textContent).toBe("P");
    expect(mark?.getAttribute("aria-hidden")).toBe("true");
    expect(await violations(container)).toEqual([]);
  });

  it("picks the logo from the brand and not the name, when one is given", () => {
    const { container } = show(<PlaceMark name="Conta corrente" brand="Nubank" />);

    expect(container.querySelector("img")?.getAttribute("src")).toBe("/brands/nubank.svg");
  });
});
