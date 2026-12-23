// The Figma `Access panel` of the signed-out screens: the raven, counterchanged at the seam, dark
// on gold in the panel and gold on the page. Wide, the seam is vertical; narrow, only the coin
// crosses it. The art overflows its box on purpose.
import type { VNode } from "preact";
import { useId } from "preact/hooks";
import { Wordmark } from "../components/atoms/wordmark.tsx";

const raven =
  "M-130.4 864L42.4 475.2C85.6 216 186.4 72 344.8 72C431.2 72 496 108 532 172.8C647.2 187.2 733.6 259.2 769.6 388.8L670.24 371.09C638.52 364.36 605.56 366.33 574.86 376.79C544.17 387.25 516.86 405.8 495.84 430.5C474.82 455.19 460.86 485.11 455.44 517.08C450.02 549.06 453.33 581.9 465.04 612.14C407.87 743.9 289.22 820.8 128.8 820.8C78.4 820.8 28 806.4 -8 784.8L-130.4 864ZM380.8 188.64C371.63 188.64 362.84 192.28 356.36 198.76C349.88 205.24 346.24 214.03 346.24 223.2C346.24 232.37 349.88 241.16 356.36 247.64C362.84 254.12 371.63 257.76 380.8 257.76C389.97 257.76 398.76 254.12 405.24 247.64C411.72 241.16 415.36 232.37 415.36 223.2C415.36 214.03 411.72 205.24 405.24 198.76C398.76 192.28 389.97 188.64 380.8 188.64Z";
const coin = { cx: 632.8, cy: 547.2, r: 136.8 };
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
