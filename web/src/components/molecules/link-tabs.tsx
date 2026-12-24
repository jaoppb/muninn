// The tabs of a section, drawn as the segmented toggle but each a page of its own.
import type { VNode } from "preact";
import { focusRing } from "../shared/classes.ts";

interface Tab {
  href: string;
  label: string;
}

interface Props {
  label: string;
  tabs: readonly Tab[];
  current: string;
}

function LinkTabs({ label, tabs, current }: Props): VNode {
  return (
    <nav aria-label={label} class="flex self-start rounded-md bg-bg-subtle p-1">
      {tabs.map((tab) => (
        <a
          key={tab.href}
          href={tab.href}
          aria-current={tab.href === current ? "page" : undefined}
          class={`flex justify-center rounded-sm border px-4 py-2 text-body-strong ${tab.href === current ? "border-border-control bg-bg-surface text-text-primary" : "border-transparent text-text-secondary"} ${focusRing}`}
        >
          {tab.label}
        </a>
      ))}
    </nav>
  );
}

export { LinkTabs };
