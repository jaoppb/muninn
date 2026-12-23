// The Figma `Place mark`: the logo of a known brand, or the first letter of the name. This and
// `place-brands.ts` are all that picks an icon for a name, so that chosen icons (#128) can
// replace them.
import type { VNode } from "preact";
import { brandOf } from "./place-brands.ts";

function initialOf(name: string): string {
  const [first = ""] = name.trim();
  return first.toLocaleUpperCase();
}

interface Props {
  // Names the letter.
  name: string;
  // Picks the logo when it is not the name, such as an account's institution.
  brand?: string;
  // 30px in a wide row, 40px elsewhere.
  compact?: boolean;
  faded?: boolean;
}

// Decorative: the name is written beside it.
function PlaceMark({ name, brand, compact = false, faded = false }: Props): VNode {
  const logo = brandOf(brand ?? name);
  const size = compact ? "size-10 lg:size-7.5" : "size-10";
  const tone = faded ? "opacity-60" : "";
  return (
    <span
      aria-hidden="true"
      data-mark={logo ?? "letter"}
      class={`inline-flex shrink-0 items-center justify-center overflow-hidden rounded-md text-text-primary text-title ${size} ${tone} ${logo === undefined ? "bg-bg-subtle" : "border border-border-default"}`}
    >
      {logo === undefined ? (
        initialOf(name)
      ) : (
        <img class="size-full" width="40" height="40" src={`/brands/${logo}.svg`} alt="" />
      )}
    </span>
  );
}

export { PlaceMark };
