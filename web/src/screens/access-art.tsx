// The Figma `Access panel` of the signed-out screens: the raven, counterchanged at the seam, dark
// on gold in the panel and gold on the page. Wide, the seam is vertical; narrow, only the coin
// crosses it. The art overflows its box on purpose.
import type { VNode } from "preact";
import { useId } from "preact/hooks";
import { coin, raven } from "../components/atoms/raven-art.ts";
import { Wordmark } from "../components/atoms/wordmark.tsx";

// Where the panel ends: across the wide art, and down the narrow one.
const seam = 640;
const fold = 232;
// Far enough to hold whatever overflows.
const reach = 4000;

function Wide(): VNode {
  const inside = useId();
  const outside = useId();
  return (
    <svg
      aria-hidden="true"
      focusable="false"
      class="pointer-events-none absolute inset-0 hidden size-full overflow-visible md:block"
      viewBox="0 0 640 900"
      preserveAspectRatio="xMaxYMax meet"
    >
      <clipPath id={inside}>
        <rect x={-reach} y={-reach} width={reach + seam} height={2 * reach} />
      </clipPath>
      <clipPath id={outside}>
        <rect x={seam} y={-reach} width={reach} height={2 * reach} />
      </clipPath>
      <g clip-path={`url(#${inside})`}>
        <g class="fill-accent-on" transform="translate(0 6)">
          <path fill-rule="evenodd" d={raven} />
          <circle {...coin} />
        </g>
      </g>
      <g clip-path={`url(#${outside})`}>
        <g class="fill-accent-solid" transform="translate(0 6)">
          <path fill-rule="evenodd" d={raven} />
          <circle {...coin} />
        </g>
      </g>
    </svg>
  );
}

function Narrow(): VNode {
  const inside = useId();
  const outside = useId();
  // The wide art, scaled into the narrow frame.
  const place = "translate(-10 20) scale(0.3818) translate(145 0)";
  return (
    <svg
      aria-hidden="true"
      focusable="false"
      class="pointer-events-none absolute inset-0 size-full overflow-visible md:hidden"
      viewBox="0 0 390 232"
      preserveAspectRatio="xMidYMax meet"
    >
      <clipPath id={inside}>
        <rect x={-reach} y={-reach} width={2 * reach} height={reach + fold} />
      </clipPath>
      <clipPath id={outside}>
        <rect x={-reach} y={fold} width={2 * reach} height={reach} />
      </clipPath>
      <g clip-path={`url(#${inside})`}>
        <g class="fill-accent-on" transform={place}>
          <path fill-rule="evenodd" d={raven} />
          <circle {...coin} />
        </g>
      </g>
      <g clip-path={`url(#${outside})`}>
        <g class="fill-accent-solid" transform={place}>
          <circle {...coin} />
        </g>
      </g>
    </svg>
  );
}

function AccessPanel({ brand }: { brand: string }): VNode {
  return (
    <div class="relative h-58 shrink-0 bg-accent-solid md:h-auto md:w-4/9">
      <Wide />
      <Narrow />
      <Wordmark name={brand} class="relative m-6 w-19 text-accent-on md:m-12 md:w-32" />
    </div>
  );
}

export { AccessPanel };
