// The loading loop of the Figma `App loading` frames; `raven-loader.css` moves each named part.
import type { VNode } from "preact";
import { markCoin, markRaven } from "./raven-art.ts";

function RavenLoader(): VNode {
  return (
    <svg
      aria-hidden="true"
      focusable="false"
      class="raven-loader loader-zoom relative size-36 overflow-visible md:size-48"
      viewBox="0 0 64 64"
    >
      <g class="loader-raven-x">
        <g class="loader-raven-y">
          <path class="loader-raven-turn fill-text-primary" fill-rule="evenodd" d={markRaven} />
        </g>
      </g>
      <g class="loader-coin-x">
        <circle class="loader-coin-y fill-accent-graphic" {...markCoin} />
      </g>
      <circle class="loader-ripple fill-none stroke-accent-graphic" {...markCoin} />
    </svg>
  );
}

export { RavenLoader };
