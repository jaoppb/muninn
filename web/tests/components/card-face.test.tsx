import { describe, expect, it } from "vitest";
import { designOf } from "../../src/components/shared/card-designs.ts";

describe("the face of a card", () => {
  it("is the drawing of its bank's product", () => {
    expect(designOf("nubank", "ultravioleta").face).toBe("ultravioleta");
    expect(designOf("inter", "win").face).toBe("inter-win");
    expect(designOf("banco-do-brasil", "infinite").face).toBe("ourocard-black");
  });

  it("is the bank's basic one for a product without a drawing, or none", () => {
    expect(designOf("nubank", undefined).face).toBe("nubank");
    expect(designOf("itau", "click").face).toBe("itau");
  });

  it("falls back for the newest products, which have no drawing", () => {
    expect(designOf("itau", "platinum").face).toBe("itau");
    expect(designOf("banco-do-brasil", "altus").face).toBe("ourocard");
    expect(designOf("caixa", "icone").face).toBe("neutral");
    expect(designOf("c6", "graphene").face).toBe("neutral");
  });

  it("is neutral for a bank outside the catalogue or without drawings", () => {
    expect(designOf(null, undefined).face).toBe("neutral");
    expect(designOf("santander", "sx").face).toBe("neutral");
  });
});
