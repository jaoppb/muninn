import { act, fireEvent, screen } from "@testing-library/preact";
import { beforeEach, describe, expect, it } from "vitest";
import { CardFace } from "../../src/components/molecules/card-face.tsx";
import { Tooltip } from "../../src/components/molecules/tooltip.tsx";
import type { FilledCard } from "../../src/components/types.ts";
import { show, violations } from "./support.tsx";

const large = { minorUnits: 15_000_000, currency: "BRL" };
const face: FilledCard = {
  limit: large,
  name: "Roxinho",
  closingDay: 23,
  dueDay: 30,
  lastFour: undefined,
  known: undefined,
  bank: undefined,
  product: undefined,
  icon: undefined,
  color: undefined,
};
const full = "Limit: R$150,000.00";

beforeEach(() => {
  localStorage.clear();
});

const tip = (): HTMLElement => screen.getByText(full).parentElement as HTMLElement;
const shown = (): boolean => tip().style.display === "block";
const hover = (pointerType: string): void => {
  fireEvent.pointerEnter(screen.getByRole("button").parentElement as Element, { pointerType });
};

function focusable(): void {
  show(
    <Tooltip text={full}>
      <button type="button">
        <CardFace {...face} />
      </button>
    </Tooltip>,
  );
}

describe("a large limit on a card", () => {
  it("shows short and is heard whole", async () => {
    show(<CardFace {...face} />);

    expect(screen.getByText("R$150K").getAttribute("aria-hidden")).toBe("true");
    expect(screen.getByText("R$150,000.00").className).toBe("sr-only");
    expect(await violations(document.body)).toEqual([]);
  });

  it("is said whole beside a hovering pointer, until it leaves", () => {
    focusable();
    expect(shown()).toBe(false);

    hover("mouse");
    expect(shown()).toBe(true);
    fireEvent.pointerLeave(screen.getByRole("button").parentElement as Element);
    expect(shown()).toBe(false);
  });

  it("is not shown by a touch", () => {
    focusable();

    hover("touch");

    expect(shown()).toBe(false);
  });

  it("is shown on keyboard focus and closed by Escape, which goes no further", () => {
    focusable();
    act(() => screen.getByRole("button").focus());
    expect(shown()).toBe(true);

    const passed = fireEvent.keyDown(document.body, { key: "Escape" });

    expect(shown()).toBe(false);
    expect(passed).toBe(false);
  });
});
