// The bank mark of a card face. Decorative: the face names the bank for a screen reader.
import type { VNode } from "preact";
import { type MarkKey, marks } from "../shared/card-marks.ts";

// `flash` is a wordmark in the display face.
function CardMark({ mark, class: size }: { mark: MarkKey | "flash"; class?: string }): VNode {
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
      class={`text-[var(--mark)] ${size ?? drawing.size}`}
    >
      {/* The white behind the letters of a mark punched out of its tile. */}
      <rect x="8" y="9" width="24" height="22" fill="var(--mark-back)" />
      <path d={drawing.path} fill="currentColor" fill-rule="evenodd" />
    </svg>
  );
}

export { CardMark };
