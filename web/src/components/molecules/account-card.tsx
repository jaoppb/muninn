import type { VNode } from "preact";
import { useI18n } from "../../i18n/context.ts";
import { formatMoney, type Money } from "../../i18n/money.ts";
import { PlaceMark } from "../atoms/place-mark.tsx";
import { ActionMenu } from "../organisms/action-menu.tsx";
import { card } from "../shared/classes.ts";
import type { Action } from "../types.ts";

interface Props {
  name: string;
  institution: string;
  balance: Money;
  archived?: boolean;
  actions: readonly Action[];
}

// A bank account with its derived balance.
function AccountCard({ name, institution, balance, archived = false, actions }: Props): VNode {
  const { locale, t } = useI18n();
  const tone = archived ? "text-text-secondary" : "text-text-primary";
  return (
    <article class={`${card} flex flex-col gap-1 ${archived ? "bg-bg-subtle" : "bg-bg-surface"}`}>
      <div class="flex items-center gap-3">
        <PlaceMark name={name} brand={institution} faded={archived} />
        <div class="min-w-0 flex-1">
          <h3 class={`text-body-strong ${tone}`}>{name}</h3>
          <p class="text-label text-text-secondary">
            {`${institution} · ${archived ? t("account.archived") : balance.currency}`}
          </p>
        </div>
        {actions.length === 0 ? null : <ActionMenu name={name} actions={actions} />}
      </div>
      <p class={`mt-2 text-amount-large tabular-nums ${tone}`}>{formatMoney(balance, locale)}</p>
    </article>
  );
}

export { AccountCard };
