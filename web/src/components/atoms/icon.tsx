import type { VNode } from "preact";
import { type IconName, paths } from "./icon-paths.ts";

interface Props {
  name: IconName;
  class?: string;
}

// Decorative: the control or text beside it carries the name.
function Icon({ name, class: extra = "" }: Props): VNode {
  return (
    <svg
      aria-hidden="true"
      focusable="false"
      class={`size-5 shrink-0 ${extra}`}
      viewBox="0 0 20 20"
      fill="none"
      stroke="currentColor"
      stroke-width="1.6"
      stroke-linecap="round"
      stroke-linejoin="round"
    >
      <path d={paths[name]} />
    </svg>
  );
}

export { Icon };
