// The fields of the Add entry form, in the order of the frames.
import type { VNode } from "preact";
import { useEffect, useRef } from "preact/hooks";
import { DateField } from "../../components/molecules/date-field.tsx";
import { Field } from "../../components/molecules/field.tsx";
import { MoneyInput } from "../../components/molecules/money-input.tsx";
import { SegmentedToggle } from "../../components/molecules/segmented-toggle.tsx";
import { Select } from "../../components/molecules/select.tsx";
import { EntityPicker } from "../../components/organisms/entity-picker.tsx";
import { TagPicker } from "../../components/organisms/tag-picker.tsx";
import { useI18n } from "../../i18n/context.ts";
import { minorDigits } from "../../i18n/currency.ts";
import { usual } from "../accounts/currencies.ts";
import type { EntryForm } from "./use-entry-form.ts";

const longestNote = 500;

function KindToggle({ state }: { state: EntryForm }): VNode {
  const { t } = useI18n();
  const { draft, problems } = state;
  return (
    <SegmentedToggle
      label={t("entry.kind")}
      hideLabel={true}
      options={[
        { value: "expense", label: t("entry.expense") },
        { value: "income", label: t("entry.income") },
      ]}
      value={draft.draft.kind}
      onChange={(kind): void => {
        problems.clear();
        draft.change(() => ({ kind }));
      }}
    />
  );
}

// An entry being amended is not edited before its lists have arrived.
function waiting({ form, amending, lists }: EntryForm): boolean {
  return form.busy || (amending !== undefined && lists.lists.status !== "ready");
}

// An amount in a currency with other decimals would be another amount: start over.
function useSameDecimals(state: EntryForm, currency: string): void {
  const digits = minorDigits(currency);
  const shown = useRef(digits);
  const { change } = state.draft;
  useEffect(() => {
    if (shown.current !== digits) {
      shown.current = digits;
      change(() => ({ minorUnits: undefined }));
    }
  }, [digits, change]);
}

function Amount({ state }: { state: EntryForm }): VNode {
  const { t } = useI18n();
  const { draft, problems, account } = state;
  const currency = account?.balance.currency ?? state.amending?.value.currency ?? usual;
  useSameDecimals(state, currency);
  const { minorUnits } = draft.draft;
  return (
    <MoneyInput
      label={t("entry.amount")}
      currency={currency}
      value={minorUnits === undefined ? undefined : { minorUnits, currency }}
      onChange={(amount): void => draft.change(() => ({ minorUnits: amount?.minorUnits }))}
      error={problems.errors.amount}
      disabled={waiting(state)}
      initialFocus={true}
    />
  );
}

function AccountSelect({ state }: { state: EntryForm }): VNode {
  const { t } = useI18n();
  const { draft, lists, problems, account, form } = state;
  const loading = lists.lists.status === "loading";
  const options = loading
    ? [{ value: "loading", label: t("common.loading") }]
    : lists.lists.accounts.map(({ id, name }) => ({ value: id, label: name }));
  return (
    <Select
      // A new list is a new control: the browser keeps a choice the old options had.
      key={lists.lists.status}
      label={t("entry.account")}
      options={options}
      value={loading ? "loading" : (account?.id ?? "")}
      onChange={(accountId): void => draft.change(() => ({ accountId }))}
      error={problems.errors.account}
      disabled={lists.lists.status !== "ready" || form.busy}
    />
  );
}

function When({ state }: { state: EntryForm }): VNode {
  const { t } = useI18n();
  const { draft, problems } = state;
  return (
    <div class="grid gap-3 md:grid-cols-2">
      <DateField
        label={t("entry.date")}
        align="start"
        value={draft.draft.date}
        onChange={(date): void => draft.change(() => ({ date }))}
        error={problems.errors.date}
        disabled={waiting(state)}
      />
      <AccountSelect state={state} />
    </div>
  );
}

// The place of an expense or the source of an income.
function Counterparty({ state }: { state: EntryForm }): VNode {
  const { draft, lists, problems, creating } = state;
  const place = draft.draft.kind === "expense";
  const catalog = place ? "places" : "sources";
  const key = place ? "placeId" : "sourceId";
  const options = lists.lists[catalog];
  return (
    <EntityPicker
      key={catalog}
      kind={place ? "place" : "source"}
      options={options}
      selected={options.find((item) => item.id === draft.draft[key])}
      onChange={(item): void => draft.change(() => ({ [key]: item?.id }))}
      onCreate={(name): void => creating.create(catalog, name)}
      error={problems.errors[place ? "place" : "source"]}
      disabled={waiting(state)}
    />
  );
}

function Details({ state }: { state: EntryForm }): VNode {
  const { t } = useI18n();
  const { draft, lists, problems, creating } = state;
  const { tags, status } = lists.lists;
  return (
    <>
      <TagPicker
        options={tags}
        selected={draft.draft.tagIds.flatMap((id) => tags.filter((tag) => tag.id === id))}
        onChange={(chosen): void => draft.change(() => ({ tagIds: chosen.map(({ id }) => id) }))}
        onCreate={(name): void => creating.create("tags", name)}
        error={problems.errors.tags}
        disabled={status === "loading" || waiting(state)}
      />
      <Field
        label={t("entry.note")}
        value={draft.draft.note}
        onChange={(note): void => draft.change(() => ({ note }))}
        error={problems.errors.note}
        input={{
          name: "note",
          autocomplete: "off",
          placeholder: t("entry.note_placeholder"),
          maxLength: longestNote,
          disabled: waiting(state),
        }}
      />
    </>
  );
}

function EntryFields({ state }: { state: EntryForm }): VNode {
  return (
    <>
      <Amount state={state} />
      <When state={state} />
      <Counterparty state={state} />
      <Details state={state} />
    </>
  );
}

export { EntryFields, KindToggle };
