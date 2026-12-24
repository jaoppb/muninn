// The faces of the Figma `Credit card`, by the bank's catalogue key and the card product.
import type { MarkKey } from "./card-marks.ts";

interface Design {
  // The key of its colours in `styles/card-faces.css`.
  readonly face: string;
  // `undefined` draws the card's own icon.
  readonly mark: MarkKey | "flash" | undefined;
  // Written beside the mark instead of the product's name; `null` writes nothing.
  readonly label?: string | null;
}

const draw = (face: string, mark: Design["mark"], label?: string | null): Design => ({
  face,
  mark,
  ...(label === undefined ? {} : { label }),
});

interface BankDesigns {
  readonly basic: Design;
  readonly products: Readonly<Record<string, Design>>;
}

const ourocard = (face: string): Design => draw(face, "bancoDoBrasil", "Ourocard");
const nubankPurple = draw("nubank", "nubank", null);

const banks: Readonly<Record<string, BankDesigns>> = {
  nubank: {
    basic: draw("nubank", "nubank"),
    products: {
      gold: nubankPurple,
      platinum: nubankPurple,
      croma: draw("croma", "nubank"),
      ultravioleta: draw("ultravioleta", "nubank"),
    },
  },
  itau: {
    basic: draw("itau", "itau"),
    products: {
      uniclass: draw("uniclass", "itau"),
      personnalite: draw("personnalite", "itau"),
      "the-one": draw("the-one", "itau"),
    },
  },
  inter: {
    basic: draw("inter", "inter"),
    products: {
      gold: draw("inter", "inter", null),
      platinum: draw("inter-platinum", "inter"),
      prime: draw("inter-prime", "inter"),
      win: draw("inter-win", "inter"),
    },
  },
  bradesco: {
    basic: draw("bradesco-neo", "bradesco"),
    products: {
      neo: draw("bradesco-neo", "bradesco"),
      like: draw("bradesco-like", "bradesco"),
      prime: draw("bradesco-prime", "bradesco"),
      black: draw("bradesco-black", "bradesco", null),
    },
  },
  "banco-do-brasil": {
    basic: ourocard("ourocard"),
    products: {
      gold: ourocard("ourocard-gold"),
      platinum: ourocard("ourocard-platinum"),
      infinite: ourocard("ourocard-black"),
    },
  },
  flash: { basic: draw("flash", "flash"), products: {} },
};

const neutral = draw("neutral", undefined);

// An unknown bank is neutral; a product without a drawing gets its bank's basic face.
function designOf(known: string | null | undefined, product: string | undefined): Design {
  const bank = banks[known ?? ""];
  if (bank === undefined) {
    return neutral;
  }
  return bank.products[product ?? ""] ?? bank.basic;
}

export { type Design, designOf };
