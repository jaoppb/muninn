import { describe, expect, it } from "vitest";
import { Glyph, ItemIcon } from "../../src/components/atoms/item-icon.tsx";
import { TagChip } from "../../src/components/atoms/tag-chip.tsx";
import { type Account, shownColor } from "../../src/screens/accounts/requests.ts";
import { show, violations } from "./support.tsx";

const classes = (container: Element): string =>
  container.firstElementChild?.getAttribute("class") ?? "";

describe("a tinted item icon", () => {
  it("fills its tile and draws its glyph in the color", async () => {
    const { container } = show(<ItemIcon kind="place" icon="bakery" color="teal" />);

    expect(classes(container)).toContain("bg-tint-teal-bg");
    expect(classes(container)).toContain("text-tint-teal-fg");
    expect(classes(container)).not.toContain("bg-bg-subtle");
    expect(await violations(container)).toEqual([]);
  });

  it("tints the default glyph of an item with no icon", () => {
    const { container } = show(<ItemIcon kind="source" icon={null} color="red" />);

    expect(classes(container)).toContain("bg-tint-red-bg");
  });

  it("keeps the usual tile without a color", () => {
    const { container } = show(<ItemIcon kind="place" icon="bakery" color={null} />);

    expect(classes(container)).toContain("bg-bg-subtle");
    expect(classes(container)).not.toContain("tint");
  });

  it("never recolors a brand logo or its tile", () => {
    const { container } = show(<ItemIcon kind="account" icon="brand-nubank" color="teal" />);

    expect(container.innerHTML).not.toContain("tint");
  });

  it("ignores a color this build does not know", () => {
    const { container } = show(<ItemIcon kind="tag" color={"gold" as "red"} />);

    expect(classes(container)).toContain("bg-bg-subtle");
  });

  it("colors a bare glyph, never a bare brand logo", () => {
    const glyph = show(<Glyph kind="tag" icon="heart" color="pink" />);
    const brand = show(<Glyph kind="tag" icon="brand-nubank" color="pink" />);

    expect(classes(glyph.container)).toContain("text-tint-pink-fg");
    expect(classes(brand.container)).not.toContain("tint");
  });
});

describe("a tinted tag chip", () => {
  it("takes the fill and the text color, its name still written", async () => {
    const { container } = show(<TagChip name="mercado" icon="heart" color="blue" />);

    expect(classes(container)).toContain("bg-tint-blue-bg");
    expect(classes(container)).toContain("text-tint-blue-fg");
    expect(container.textContent).toContain("mercado");
    expect(await violations(container)).toEqual([]);
  });

  it("tints the chip of a brand tag and leaves the logo", () => {
    const { container } = show(<TagChip name="roxo" icon="brand-nubank" color="purple" />);

    expect(classes(container)).toContain("bg-tint-purple-bg");
    expect(container.querySelector("img")?.getAttribute("class")).not.toContain("tint");
  });

  it("stays gold while selected", () => {
    const { container } = show(
      <TagChip name="mercado" color="blue" selected={true} onToggle={(): void => undefined} />,
    );

    expect(classes(container)).toContain("bg-accent-subtle");
    expect(classes(container)).not.toContain("tint");
  });
});

const account = (icon: string | null, color: string | null): Account =>
  ({
    look: { icon, color },
    bank: { look: { icon: "bank", color: "green" } },
  }) as unknown as Account;

describe("the color an account is drawn with", () => {
  it.each([
    ["its own color first", account(null, "red"), "red"],
    ["its bank's while it borrows the bank's icon", account(null, null), "green"],
    ["none with its own icon and no color", account("wallet", null), null],
  ])("takes %s", (_, held, expected) => {
    expect(shownColor(held)).toBe(expected);
  });
});
