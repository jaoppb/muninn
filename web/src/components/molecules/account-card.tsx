import type { VNode } from "preact";
import { useI18n } from "../../i18n/context.ts";
import { formatMoney, type Money } from "../../i18n/money.ts";
import { ItemIcon } from "../atoms/item-icon.tsx";
import { ActionMenu } from "../organisms/action-menu.tsx";
import { card } from "../shared/classes.ts";
import type { ColorKey } from "../shared/color-catalogue.ts";
import type { IconKey } from "../shared/icon-catalogue.ts";
import type { Action } from "../types.ts";

interface Props {
  name: string;
  institution: string;
  icon?: IconKey | null | undefined;
  color?: ColorKey | null | undefined;
  balance: Money;
  archived?: boolean;
  actions: readonly Action[];
}

// A bank account with its derived balance.
function AccountCard(props: Props): VNode {
  const { name, institution, icon, color, balance, archived = false, actions } = props;
  const { locale, t } = useI18n();
  const tone = archived ? "text-text-secondary" : "text-text-primary";
  return (
    <article class={`${card} flex flex-col gap-1 ${archived ? "bg-bg-subtle" : "bg-bg-surface"}`}>
      <div class="flex items-center gap-3">
        <ItemIcon kind="account" icon={icon} color={color} faded={archived} />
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
