import type { ButtonHTMLAttributes, VNode } from "preact";
import { focusRing } from "../shared/classes.ts";
import { Icon } from "./icon.tsx";
import type { IconName } from "./icon-paths.ts";

interface Props extends Omit<ButtonHTMLAttributes, "class" | "icon" | "label"> {
  icon: IconName;
  // The accessible name: the button shows no text.
  label: string;
  // The secondary colour of a row or card menu.
  quiet?: boolean;
}

// 44px touch target on narrow screens, 32px from 768px up.
function IconButton({ icon, label, quiet = false, ...rest }: Props): VNode {
  return (
    <button
      type="button"
      {...rest}
      aria-label={label}
      class={`inline-flex size-11 shrink-0 cursor-pointer items-center justify-center rounded-md ${quiet ? "text-text-secondary" : "text-text-primary"} enabled:hover:bg-bg-subtle disabled:cursor-default disabled:opacity-45 md:size-8 ${focusRing}`}
    >
      <Icon name={icon} />
    </button>
  );
}

export { IconButton };
