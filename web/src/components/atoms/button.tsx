import type { ButtonHTMLAttributes, ComponentChildren, VNode } from "preact";
import { focusRing } from "../shared/classes.ts";
import { Icon } from "./icon.tsx";

type Variant = "primary" | "secondary" | "ghost" | "danger";

const variants: Record<Variant, string> = {
  primary: "bg-accent-solid text-accent-on enabled:hover:bg-accent-hover",
  secondary:
    "border border-border-control bg-bg-surface text-text-primary enabled:hover:bg-bg-subtle",
  ghost: "text-accent-text enabled:hover:bg-accent-subtle",
  danger: "bg-danger-solid text-danger-on enabled:hover:bg-danger-hover",
};

interface Props extends Omit<ButtonHTMLAttributes, "class" | "loading" | "onClick"> {
  variant?: Variant;
  loading?: boolean;
  block?: boolean;
  onClick?: (() => void) | undefined;
  children: ComponentChildren;
}

// A loading button stays focusable, so the keyboard does not lose its place, but does nothing.
function Button(props: Props): VNode {
  const { variant = "primary", loading = false, block = false, onClick, children, ...rest } = props;
  return (
    <button
      type="button"
      {...rest}
      class={`inline-flex h-10 shrink-0 cursor-pointer items-center justify-center gap-2 rounded-md px-4 text-body-strong disabled:cursor-default disabled:opacity-45 ${variants[variant]} ${block ? "w-full" : ""} ${focusRing}`}
      aria-disabled={loading}
      aria-busy={loading}
      onClick={(event): void => {
        if (loading) {
          event.preventDefault();
          return;
        }
        onClick?.();
      }}
    >
      {loading ? <Icon name="spinner" class="motion-safe:animate-spin" /> : null}
      {children}
    </button>
  );
}

export { Button };
