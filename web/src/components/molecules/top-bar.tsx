import type { ComponentChildren, VNode } from "preact";

// The narrow header. `children` is the user menu button.
function TopBar({ title, children }: { title: string; children: ComponentChildren }): VNode {
  return (
    <header class="flex items-center justify-between border-border-default border-b bg-bg-surface px-4 py-3 md:hidden">
      <p class="text-title text-text-primary">{title}</p>
      {children}
    </header>
  );
}

export { TopBar };
