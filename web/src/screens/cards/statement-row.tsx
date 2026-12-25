// A line of a statement and the titled list it sits in.
import type { ComponentChildren, VNode } from "preact";
import { ActionMenu } from "../../components/organisms/action-menu.tsx";
import type { Action } from "../../components/types.ts";
import { useI18n } from "../../i18n/context.ts";
import { formatMoney, type Money } from "../../i18n/money.ts";

interface RowProps {
  mark: ComponentChildren;
  name: string;
  note: ComponentChildren;
  amount: Money;
  // What comes off the statement is written with a minus.
  taken?: boolean | undefined;
  actions?: readonly Action[] | undefined;
  // Names the menu when the row's name alone would not say which line it is.
  menuName?: string | undefined;
}

function Row(props: RowProps): VNode {
  const { locale } = useI18n();
  const { mark, name, note, amount, taken = false, actions, menuName = name } = props;
  return (
    <li class="flex items-center gap-3 border-border-default border-b px-4 py-3 last:border-b-0">
      {mark}
      <div class="flex min-w-0 flex-1 flex-col">
        <span class="break-words text-body-strong text-text-primary">{name}</span>
        <span class="text-label text-text-secondary">{note}</span>
      </div>
      <span class="whitespace-nowrap text-amount tabular-nums text-text-primary">
        {`${taken ? "− " : ""}${formatMoney(amount, locale)}`}
      </span>
      {actions === undefined ? (
        <span aria-hidden="true" class="size-8 shrink-0" />
      ) : (
        <ActionMenu name={menuName} actions={actions} />
      )}
    </li>
  );
}

function Section({ title, children }: { title: string; children: ComponentChildren }): VNode {
  return (
    <section class="flex flex-col gap-3">
      <h2 class="text-title text-text-primary">{title}</h2>
      {children}
    </section>
  );
}

function List({ children }: { children: ComponentChildren }): VNode {
  return (
    <ul class="flex flex-col rounded-lg border border-border-default bg-bg-surface">{children}</ul>
  );
}

// The square an icon that is no item's sits in.
function Tile({ children }: { children: ComponentChildren }): VNode {
  return (
    <span class="inline-flex size-10 shrink-0 items-center justify-center rounded-md bg-bg-subtle text-text-primary">
      {children}
    </span>
  );
}

export { List, Row, Section, Tile };
