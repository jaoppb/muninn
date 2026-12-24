// The names that suggest a brand logo. This list may grow; the copies in the server's event
// upcasters are frozen.
import type { BrandKey, IconKey } from "./icon-catalogue.ts";
import { folded } from "./use-combobox.ts";

const aliases: Readonly<Record<BrandKey, readonly string[]>> = {
  "brand-banco-do-brasil": ["banco do brasil", "bb"],
  "brand-banco-pan": ["pan", "banco pan"],
  "brand-banrisul": ["banrisul"],
  "brand-bradesco": ["bradesco", "banco bradesco"],
  "brand-btg-pactual": ["btg", "btg pactual"],
  "brand-c6": ["c6", "c6 bank"],
  "brand-caixa": ["caixa", "caixa economica federal"],
  "brand-flash": ["flash"],
  "brand-icloud": ["icloud"],
  "brand-inter": ["inter", "banco inter"],
  "brand-itau": ["itau", "banco itau", "itau unibanco"],
  "brand-mercado-pago": ["mercado pago"],
  "brand-neon": ["neon", "banco neon"],
  "brand-netflix": ["netflix"],
  "brand-nubank": ["nubank", "nu", "nu bank"],
  "brand-pagbank": ["pagbank", "pagseguro"],
  "brand-picpay": ["picpay"],
  "brand-safra": ["safra", "banco safra"],
  "brand-santander": ["santander", "banco santander"],
  "brand-sicoob": ["sicoob"],
  "brand-sicredi": ["sicredi"],
  "brand-spotify": ["spotify"],
  "brand-wise": ["wise", "transferwise"],
  "brand-xp": ["xp", "xp investimentos"],
};

// What the person picked: `null` is Default, `undefined` is nothing yet.
type Picked = IconKey | null | undefined;

function brandFor(name: string): BrandKey | undefined {
  const asked = folded(name);
  const found = Object.entries(aliases).find(([, names]) => names.includes(asked));
  return found?.[0] as BrandKey | undefined;
}

// The icon to show and save: the pick, else the brand the name suggests.
function iconOf(picked: Picked, name: string): IconKey | null {
  return picked === undefined ? (brandFor(name) ?? null) : picked;
}

export type { Picked };
export { brandFor, iconOf };
