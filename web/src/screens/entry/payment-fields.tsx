// How an entry was paid and which accounts move: each option with its icon and name.
import type { VNode } from "preact";
import { ItemIcon } from "../../components/atoms/item-icon.tsx";
import { PaymentIcon } from "../../components/atoms/payment-icon.tsx";
import { DateField } from "../../components/molecules/date-field.tsx";
import { IconSelect } from "../../components/organisms/icon-select.tsx";
import type { IconOption } from "../../components/types.ts";
import { useI18n } from "../../i18n/context.ts";
import { type Account, shownColor, shownIcon } from "../accounts/requests.ts";
import { bankedOf } from "../cards/requests.ts";
import { destinations, payers } from "./draft.ts";
import { methodsFor } from "./method.ts";
import type { EntryForm } from "./use-entry-form.ts";
import { fixed, waiting } from "./waiting.ts";

// An income's first option. Its blank icon keeps the names of the list aligned, and takes no room
// in the field.
const notInformed = (label: string): IconOption => ({
  value: "none",
  label,
  icon: <span aria-hidden="true" class="size-6 shrink-0 [[role=combobox]>&]:hidden" />,
});

function Method({ state }: { state: EntryForm }): VNode {
  const { t } = useI18n();
  const { draft, problems, method } = state;
  const kind = draft.draft.kind === "income" ? "income" : "expense";
  const allowed = methodsFor(kind);
  const methods = allowed.map((type) => ({
    value: type as string,
    label: t(`method.${type}`),
    icon: <PaymentIcon method={type} />,
  }));
  const income = kind === "income";
  const options = income ? [notInformed(t("method.not_informed")), ...methods] : methods;
  return (
    <IconSelect
      label={t("entry.method")}
      options={options}
      value={method ?? (income ? "none" : "")}
      onChange={(value): void =>
        draft.change(() => ({ method: allowed.find((type) => type === value) }))
      }
      error={problems.errors.method}
      disabled={fixed(state)}
    />
  );
}

// A boleto may say when it is due; the field starts over with every boleto.
function DueDate({ state }: { state: EntryForm }): VNode {
  const { t } = useI18n();
  const { draft, problems } = state;
  return (
    <DateField
      label={t("entry.due_date")}
      align="start"
      value={draft.draft.dueDate}
      onChange={(dueDate): void => draft.change(() => ({ dueDate }))}
      onText={(text): void => draft.change(() => ({ dueText: text }))}
      error={problems.errors.due}
      disabled={waiting(state)}
    />
  );
}

function MethodFields({ state }: { state: EntryForm }): VNode {
  return (
    <>
      <Method state={state} />
      {state.method === "boleto" ? <DueDate state={state} /> : null}
    </>
  );
}

interface AccountProps {
  state: EntryForm;
  label: string;
  accounts: readonly Account[];
  chosen: Account | undefined;
  onChange: (id: string) => void;
  error: string | undefined;
  group?: string;
}

function AccountSelect({ state, accounts, chosen, ...props }: AccountProps): VNode {
  const { t } = useI18n();
  const { status } = state.lists.lists;
  const loading = status === "loading";
  const options: IconOption[] = accounts.map((account) => ({
    value: account.id,
    label: account.name,
    icon: (
      <ItemIcon kind="account" icon={shownIcon(account)} color={shownColor(account)} size="cell" />
    ),
  }));
  return (
    <IconSelect
      {...props}
      options={
        loading ? [{ value: "loading", label: t("common.loading"), icon: <span /> }] : options
      }
      value={loading ? "loading" : (chosen?.id ?? "")}
      // An empty list is not opened: "To" waits for "From".
      disabled={status !== "ready" || options.length === 0 || state.form.busy}
    />
  );
}

// The card of an expense on a card. With none, the field says where to add one.
function PaidWithCard({ state }: { state: EntryForm }): VNode {
  const { t } = useI18n();
  const { draft, lists, problems, card } = state;
  const { status, cards } = lists.lists;
  const none = status === "ready" && cards.length === 0;
  const options: IconOption[] = cards.map((one) => ({
    value: one.id,
    label: one.name,
    icon: (
      <ItemIcon
        kind="card"
        icon={shownIcon(bankedOf(one))}
        color={shownColor(bankedOf(one))}
        size="cell"
      />
    ),
  }));
  return (
    <IconSelect
      label={t("entry.paid_with")}
      group={t("nav.cards")}
      options={options}
      value={card?.id ?? ""}
      onChange={(cardId): void => draft.change(() => ({ cardId }))}
      error={none ? t("entry.no_card") : problems.errors.card}
      // With no card it looks as drawn, not dimmed; there is just nothing to open.
      disabled={status !== "ready" || fixed(state)}
    />
  );
}

// The account of an expense or income, or the card of an expense.
function PaidWith({ state }: { state: EntryForm }): VNode {
  return state.method === "credit_card" ? (
    <PaidWithCard state={state} />
  ) : (
    <PaidWithAccount state={state} />
  );
}

function PaidWithAccount({ state }: { state: EntryForm }): VNode {
  const { t } = useI18n();
  const { draft, lists, problems, account } = state;
  const expense = draft.draft.kind === "expense";
  return (
    <AccountSelect
      state={state}
      label={t(expense ? "entry.paid_with" : "entry.account")}
      accounts={lists.lists.accounts}
      chosen={account}
      onChange={(accountId): void => draft.change(() => ({ accountId }))}
      error={problems.errors.account}
      {...(expense ? { group: t("entry.accounts_group") } : {})}
    />
  );
}

// "From" offers the accounts that have somewhere to go, "To" the others of its currency.
function TransferAccounts({ state }: { state: EntryForm }): VNode {
  const { t } = useI18n();
  const { draft, lists, problems, account, to } = state;
  const { accounts } = lists.lists;
  return (
    <div class="grid gap-3 md:grid-cols-2">
      <AccountSelect
        state={state}
        label={t("entry.from")}
        accounts={payers("transfer", accounts)}
        chosen={account}
        onChange={(accountId): void => draft.change(() => ({ accountId }))}
        error={problems.errors.account}
      />
      <AccountSelect
        state={state}
        label={t("entry.to")}
        accounts={destinations(accounts, account)}
        chosen={to}
        onChange={(toId): void => draft.change(() => ({ toId }))}
        error={problems.errors.to}
      />
    </div>
  );
}

export { MethodFields, PaidWith, TransferAccounts };
