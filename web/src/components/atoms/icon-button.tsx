import type { ButtonHTMLAttributes, VNode } from "preact";
import { focusRing } from "../shared/classes.ts";
import { Icon } from "./icon.tsx";
import type { IconName } from "./icon-paths.ts";

interface Props extends Omit<ButtonHTMLAttributes, "class" | "icon" | "label"> {
  icon: IconName;
  // The accessible name: the button shows no text.
  label: string;
}

// 44px touch target on narrow screens, 32px from 768px up.
function IconButton({ icon, label, ...rest }: Props): VNode {
  return (
    <button
      type="button"
      {...rest}
      aria-label={label}
      class={`inline-flex size-11 shrink-0 cursor-pointer items-center justify-center rounded-md text-text-primary enabled:hover:bg-bg-subtle disabled:cursor-default disabled:opacity-45 md:size-8 ${focusRing}`}
    >
      <Icon name={icon} />
    </button>
  );
}

export { IconButton };
