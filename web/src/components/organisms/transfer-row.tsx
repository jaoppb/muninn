// The transfer rows of the Figma `Entry row`: a table row from 1024px up, stacked below.
import { ArrowLeftRight } from "lucide-preact";
import type { VNode } from "preact";
import { useI18n } from "../../i18n/context.ts";
import { formatDayMonth } from "../../i18n/date.ts";
import { formatMoney } from "../../i18n/money.ts";
import { Icon } from "../atoms/icon.tsx";
import { TagChip } from "../atoms/tag-chip.tsx";
import type { Action, Transfer } from "../types.ts";
import { ActionMenu } from "./action-menu.tsx";

interface Props {
  transfer: Transfer;
  actions: readonly Action[];
}

// Where it left and where it went; the chevron reads as "to".
function Route({ transfer }: { transfer: Transfer }): VNode {
  const { t } = useI18n();
  const tone = transfer.voided === true ? "text-text-secondary" : "text-text-primary";
  return (
    <span class={`flex flex-wrap items-center gap-x-1.5 text-body-strong ${tone}`}>
      <span>{transfer.from}</span>
      <Icon name="chevron-right" class="size-4" />
      <span class="sr-only">{t("transfers.to")}</span>
      <span>{transfer.to}</span>
    </span>
  );
}

function Main({ transfer }: { transfer: Transfer }): VNode {
  const { locale, t } = useI18n();
  return (
    <div class="flex min-w-0 flex-1 flex-col items-start gap-1 lg:flex-row lg:items-center lg:gap-2">
      <Route transfer={transfer} />
      <span class="text-label text-text-secondary lg:hidden">
        {`${formatDayMonth(transfer.date, locale)} · ${t("transfers.what")}`}
      </span>
      <span class="flex flex-wrap gap-1">
        {transfer.tags.map((tag) => (
          <TagChip key={tag.name} name={tag.name} icon={tag.icon} />
        ))}
      </span>
      {transfer.voided === true ? (
        <span class="text-label text-text-secondary">{t("entry.voided")}</span>
      ) : null}
    </div>
  );
}

// Neither income nor expense: the amount has no sign and no colour.
function TransferRow({ transfer, actions }: Props): VNode {
  const { locale, t } = useI18n();
  const { from, to, voided = false } = transfer;
  return (
    <li class="flex items-center gap-3 border-border-default border-b bg-bg-surface px-4 py-3">
      <span class="hidden w-14 text-body text-text-secondary lg:block">
        {formatDayMonth(transfer.date, locale)}
      </span>
      <span
        aria-hidden="true"
        class={`inline-flex size-10 shrink-0 items-center justify-center rounded-md bg-bg-subtle text-text-primary lg:size-7.5 ${voided ? "opacity-60" : ""}`}
      >
        <ArrowLeftRight class="size-5 lg:size-4" />
      </span>
      <Main transfer={transfer} />
      <span class="hidden w-45 text-body text-text-secondary lg:block">{t("transfers.what")}</span>
      <span
        class={`whitespace-nowrap text-right text-amount tabular-nums lg:w-35 ${voided ? "text-text-secondary" : "text-text-primary"}`}
      >
        {formatMoney(transfer.amount, locale)}
      </span>
      {actions.length === 0 ? (
        <span class="size-8 shrink-0" />
      ) : (
        <ActionMenu name={t("transfers.name", { from, to })} actions={actions} />
      )}
    </li>
  );
}

export { TransferRow };
