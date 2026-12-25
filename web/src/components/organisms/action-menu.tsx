import type { VNode } from "preact";
import { useEffect, useRef } from "preact/hooks";
import { useI18n } from "../../i18n/context.ts";
import { IconButton } from "../atoms/icon-button.tsx";
import { popup } from "../shared/classes.ts";
import { useDisclosure } from "../shared/use-dismiss.ts";
import { useNarrow } from "../shared/use-narrow.ts";
import type { Action } from "../types.ts";
import { Popup } from "./popup.tsx";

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
  const narrow = useNarrow();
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
      class="flex flex-col"
      onKeyDown={(event): void => {
        const step = steps.get(event.key);
        // A sheet keeps the focus: Tab goes on to its close button.
        if (event.key === "Tab" && !narrow) {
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
          class="min-h-9 cursor-pointer rounded-sm p-2 max-md:min-h-11 text-left text-body text-text-primary outline-none hover:bg-bg-subtle focus-visible:bg-accent-subtle focus-visible:outline-2 focus-visible:outline-accent-graphic focus-visible:outline-solid"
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

const box = {
  class: `${popup} w-45 border-border-control`,
  align: "end",
  fit: "move",
} as const;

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
      {menu.open ? (
        <Popup title={name} onClose={menu.close} box={box}>
          <Menu actions={actions} onDone={menu.close} />
        </Popup>
      ) : null}
    </div>
  );
}

export { ActionMenu };
