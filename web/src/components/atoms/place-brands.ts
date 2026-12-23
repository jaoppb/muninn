// Which brand logo a name gets.
// Each logo file of `public/brands` and the names, already normalized, that it answers to.
const brands: Readonly<Record<string, readonly string[]>> = {
  "banco-do-brasil": ["banco do brasil", "bb"],
  bradesco: ["bradesco", "banco bradesco"],
  flash: ["flash"],
  icloud: ["icloud"],
  inter: ["inter", "banco inter"],
  itau: ["itau", "banco itau", "itau unibanco"],
  netflix: ["netflix"],
  nubank: ["nubank", "nu", "nu bank"],
  spotify: ["spotify"],
};

const accents = /\p{Diacritic}/gu;
const spaces = /\s+/gu;

// Without case, accents and surplus spaces.
function normalize(name: string): string {
  return name.normalize("NFD").replace(accents, "").replace(spaces, " ").trim().toLowerCase();
}

function brandOf(name: string): string | undefined {
  const asked = normalize(name);
  return Object.entries(brands).find(([, names]) => names.includes(asked))?.[0];
}

export { brandOf };
