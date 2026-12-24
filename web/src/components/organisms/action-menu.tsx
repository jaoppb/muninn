import type { VNode } from "preact";
import { useEffect, useRef } from "preact/hooks";
import { useI18n } from "../../i18n/context.ts";
import { IconButton } from "../atoms/icon-button.tsx";
import { popup } from "../shared/classes.ts";
import { useDisclosure } from "../shared/use-dismiss.ts";
import type { Action } from "../types.ts";

type Step = (index: number, count: number) => number;

const steps: ReadonlyMap<string, Step> = new Map<string, Step>([
  ["ArrowDown", (index, count) => (index + 1) % count],
  ["ArrowUp", (index, count) => (index - 1 + count) % count],
  ["Home", () => 0],
  ["End", (_, count) => count - 1],
]);

function itemsOf(menu: HTMLElement): HTMLElement[] {
  return [...menu.querySelectorAll<HTMLElement>("button")];
}

function Menu({ actions, onDone }: { actions: readonly Action[]; onDone: () => void }): VNode {
  const menu = useRef<HTMLDivElement>(null);
  useEffect(() => {
    if (menu.current !== null) {
      itemsOf(menu.current)[0]?.focus();
    }
  }, []);
  return (
    <div
      ref={menu}
      role="menu"
      tabIndex={-1}
      class={`${popup} top-full right-0 flex w-45 flex-col border-border-control`}
      onKeyDown={(event): void => {
        const step = steps.get(event.key);
        if (event.key === "Tab") {
          onDone();
        }
        if (step !== undefined) {
          event.preventDefault();
          const items = itemsOf(event.currentTarget);
          const current = items.indexOf(document.activeElement as HTMLElement);
          items[step(current, items.length)]?.focus();
        }
      }}
    >
      {actions.map((action) => (
        <button
          key={action.label}
          type="button"
          role="menuitem"
          tabIndex={-1}
          class="cursor-pointer rounded-sm p-2 text-left text-body text-text-primary outline-none hover:bg-bg-subtle focus-visible:bg-accent-subtle focus-visible:outline-2 focus-visible:outline-accent-graphic focus-visible:outline-solid"
          onClick={(): void => {
            onDone();
            action.onSelect();
          }}
        >
          {action.label}
        </button>
      ))}
    </div>
  );
}

// The actions of a row or card, behind its more button. `name` says whose they are.
function ActionMenu({ name, actions }: { name: string; actions: readonly Action[] }): VNode {
  const { t } = useI18n();
  const menu = useDisclosure();
  return (
    <div ref={menu.root} class="relative inline-flex">
      <IconButton
        icon="more"
        quiet={true}
        label={t("common.actions_for", { name })}
        aria-haspopup="menu"
        aria-expanded={menu.open}
        onClick={menu.toggle}
      />
      {menu.open ? <Menu actions={actions} onDone={menu.close} /> : null}
    </div>
  );
}

export { ActionMenu };
