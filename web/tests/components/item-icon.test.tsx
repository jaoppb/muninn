import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";
import { ItemIcon } from "../../src/components/atoms/item-icon.tsx";
import { PaymentIcon } from "../../src/components/atoms/payment-icon.tsx";
import { brandFor } from "../../src/components/shared/brand-aliases.ts";
import { pickable } from "../../src/components/shared/icon-catalogue.ts";
import { show, violations } from "./support.tsx";

const drawn = (container: Element): string | null | undefined =>
  container.querySelector("[data-icon]")?.getAttribute("data-icon");

describe("the item icon", () => {
  it.each([
    ["account", "bank"],
    ["card", "card"],
    ["place", "store"],
    ["source", "payer"],
    ["tag", "tag"],
  ] as const)("draws the default of a %s with no icon", (kind, key) => {
    const { container } = show(<ItemIcon kind={kind} icon={null} />);

    expect(drawn(container)).toBe(key);
  });

  it("draws the chosen icon, hidden from assistive technology", async () => {
    const { container } = show(<ItemIcon kind="place" icon="bakery" />);

    expect(drawn(container)).toBe("bakery");
    expect(container.firstElementChild?.getAttribute("aria-hidden")).toBe("true");
    expect(container.textContent).toBe("");
    expect(await violations(container)).toEqual([]);
  });

  it("draws a brand as its own logo", () => {
    const { container } = show(<ItemIcon kind="source" icon="brand-nubank" />);

    expect(container.querySelector("img")?.getAttribute("src")).toBe("/brands/nubank.svg");
  });

  it("draws the default for a key this build does not know", () => {
    const { container } = show(<ItemIcon kind="tag" icon={"from-the-future" as "tag"} />);

    expect(drawn(container)).toBe("tag");
  });

  it("still draws a retired key, which the picker no longer offers", () => {
    const offered = pickable(new Set(["bar"])).flatMap((group) => group.keys);
    const { container } = show(<ItemIcon kind="place" icon="bar" />);

    expect(offered).not.toContain("bar");
    expect(offered).toContain("cafe");
    expect(drawn(container)).toBe("bar");
  });
});

describe("the brand suggestion", () => {
  it.each([
    ["Nubank", "brand-nubank"],
    ["  ITAÚ ", "brand-itau"],
    ["Banco  Inter", "brand-inter"],
    ["BB", "brand-banco-do-brasil"],
    ["bradesco", "brand-bradesco"],
    ["Flash", "brand-flash"],
    ["Netflix", "brand-netflix"],
    ["Spotify", "brand-spotify"],
    ["iCloud", "brand-icloud"],
    ["Caixa", "brand-caixa"],
    ["Caixa Econômica Federal", "brand-caixa"],
    ["Banco Santander", "brand-santander"],
    ["C6 Bank", "brand-c6"],
    ["BTG", "brand-btg-pactual"],
    ["BTG Pactual", "brand-btg-pactual"],
    ["XP Investimentos", "brand-xp"],
    ["Mercado Pago", "brand-mercado-pago"],
    ["PicPay", "brand-picpay"],
    ["Banco Neon", "brand-neon"],
    ["Sicoob", "brand-sicoob"],
    ["Sicredi", "brand-sicredi"],
    ["Banrisul", "brand-banrisul"],
    ["Banco Safra", "brand-safra"],
    ["PagSeguro", "brand-pagbank"],
    ["Banco Pan", "brand-banco-pan"],
    ["TransferWise", "brand-wise"],
  ])("knows %j as %s", (name, key) => {
    expect(brandFor(name)).toBe(key);
  });

  it.each(["Internet fibra", "Nubank conta PJ", "Padaria Central", ""])(
    "suggests nothing for %j",
    (name) => {
      expect(brandFor(name)).toBeUndefined();
    },
  );
});

describe("the payment method icons", () => {
  it.each(["pix", "boleto", "debit", "cash", "ted"] as const)(
    "draws %s hidden from assistive technology",
    (method) => {
      const { container } = show(<PaymentIcon method={method} />);

      expect(container.firstElementChild?.getAttribute("aria-hidden")).toBe("true");
      expect(container.firstElementChild?.getAttribute("class")).toContain("size-6");
    },
  );

  it("draws Pix with the Central Bank's symbol", () => {
    const { container } = show(<PaymentIcon method="pix" />);

    expect(container.querySelector("img")?.getAttribute("src")).toBe("/brands/pix.svg");
  });
});

describe("the licence of the icon set", () => {
  it("ships with the app as the package states it", () => {
    const served = readFileSync("public/licenses/lucide.txt", "utf8");

    expect(served).toBe(readFileSync("node_modules/lucide-preact/LICENSE", "utf8"));
  });
});
