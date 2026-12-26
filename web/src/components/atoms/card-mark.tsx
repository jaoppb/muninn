// The bank mark of a card face. Decorative: the face names the bank for a screen reader.
import type { VNode } from "preact";
import { type MarkKey, marks } from "../shared/card-marks.ts";

// The line under a mark, in the units of the Itaú drawing: close under it on a card, so that it shows
// on a card behind another, and thicker on a thumbnail, to stay 1px.
const lines = { card: { y: 37.9, height: 1.8 }, small: { y: 40.6, height: 2.4 } } as const;

interface Props {
  mark: MarkKey | "flash";
  class?: string;
  small?: boolean;
}

// `flash` is a wordmark in the display face.
function CardMark({ mark, class: size, small = false }: Props): VNode {
  if (mark === "flash") {
    return (
      <span aria-hidden="true" class="font-display text-title text-[var(--mark)]">
        {mark}
      </span>
    );
  }
  const drawing = marks[mark];
  return (
    <svg
      aria-hidden="true"
      viewBox={drawing.box}
      class={`overflow-visible text-[var(--mark)] ${size ?? drawing.size}`}
    >
      {/* The white behind the letters of a mark punched out of its tile: past every letter, so the
          card does not show at their edges, and short of the edge of the tile. */}
      <rect x="4.6" y="13" width="30.8" height="20" fill="var(--mark-back)" />
      <path d={drawing.path} fill="currentColor" fill-rule="evenodd" />
      <rect x="3" width="34" {...lines[small ? "small" : "card"]} fill="var(--mark-line)" />
    </svg>
  );
}

export { CardMark };
