// The rows of the list and the way to the next page.
import type { VNode } from "preact";
import { Button } from "../../components/atoms/button.tsx";
import { Alert } from "../../components/molecules/alert.tsx";
import { EntryRow } from "../../components/organisms/entry-row.tsx";
import { TableHeader } from "../../components/organisms/table-header.tsx";
import { TransferRow } from "../../components/organisms/transfer-row.tsx";
import type { Entry as Row } from "../../components/types.ts";
import { useI18n } from "../../i18n/context.ts";
import { shownColor, shownIcon } from "../accounts/requests.ts";
import { accountIdOf, type Choices, type Entry, type Item, type Transfer } from "./requests.ts";
import type { More } from "./use-entries.ts";
import type { Names } from "./use-names.ts";

type Named = Names["places"][number];

function rowOf(entry: Entry, names: Names, onCard: string): Row {
  const itemIn = (list: readonly Named[], id: string): Named | undefined =>
    list.find((item) => item.id === id);
  const who =
    entry.kind === "expense"
      ? itemIn(names.places, entry.placeId)
      : itemIn(names.sources, entry.sourceId);
  const accountId = accountIdOf(entry);
  const account = names.accounts.find((held) => held.id === accountId);
  return {
    kind: entry.kind,
    date: entry.date,
    name: who?.name ?? "",
    icon: who?.icon,
    color: who?.color,
    account: accountId === undefined ? onCard : (account?.name ?? ""),
    accountIcon: account === undefined ? undefined : shownIcon(account),
    accountColor: account === undefined ? undefined : shownColor(account),
    onCard: accountId === undefined,
    tags: entry.tagIds.flatMap((id) => itemIn(names.tags, id) ?? []),
    amount: entry.value,
    voided: entry.voided,
  };
}

function transferRowOf(transfer: Transfer, names: Names) {
  const side = (id: string) => {
    const account = names.accounts.find((held) => held.id === id);
    return account === undefined
      ? { name: "", icon: null }
      : { name: account.name, icon: shownIcon(account), color: shownColor(account) };
  };
  return {
    date: transfer.date,
    from: side(transfer.sourceAccountId),
    to: side(transfer.destinationAccountId),
    tags: transfer.tagIds.flatMap((id) => names.tags.find((tag) => tag.id === id) ?? []),
    amount: transfer.value,
    voided: transfer.voided,
  };
}

interface Props {
  items: readonly Item[];
  // Of the list: a transfer list has its own column names.
  transfers: boolean;
  names: Names;
  choices: Choices;
}

// A voided entry accepts no further change. The form cannot choose a card before #42, so a card
// expense is only voided.
function actionsOf(entry: Item, choices: Choices, t: ReturnType<typeof useI18n>["t"]) {
  if (entry.voided) {
    return [];
  }
  const amend = { label: t("entries.amend"), onSelect: () => choices.onAmend(entry) };
  const cancel = { label: t("entries.void"), onSelect: () => choices.onVoid(entry) };
  return accountIdOf(entry) === undefined ? [cancel] : [amend, cancel];
}

function Rows({ items, transfers, names, choices }: Props): VNode {
  const { t } = useI18n();
  return (
    <div class="overflow-clip rounded-lg border border-border-default md:rounded-none md:border-0">
      <TableHeader transfers={transfers} />
      <ul>
        {items.map((entry) =>
          entry.kind === "transfer" ? (
            <TransferRow
              key={`transfer:${entry.id}`}
              transfer={transferRowOf(entry, names)}
              actions={actionsOf(entry, choices, t)}
            />
          ) : (
            <EntryRow
              key={`${entry.kind}:${entry.id}`}
              entry={rowOf(entry, names, t("entries.credit_card"))}
              actions={actionsOf(entry, choices, t)}
            />
          ),
        )}
      </ul>
    </div>
  );
}

interface NextProps {
  more: More;
  transfers: boolean;
  onMore: () => void;
}

function NextPage({ more, transfers, onMore }: NextProps): VNode {
  const { t } = useI18n();
  const failed = more === "failed";
  return (
    <div class="flex flex-col items-center gap-3">
      {failed ? (
        <Alert
          kind="error"
          message={t(transfers ? "transfers.more_failed" : "entries.more_failed")}
        />
      ) : null}
      <Button
        variant={failed ? "primary" : "secondary"}
        loading={more === "loading"}
        onClick={onMore}
      >
        {t(failed ? "common.retry" : "entries.load_more")}
      </Button>
    </div>
  );
}

export { NextPage, Rows };
