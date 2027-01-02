// The entries: the filters kept in the address, the list they leave and what changes it.
import type { VNode } from "preact";
import { useEffect, useRef, useState } from "preact/hooks";
import { useLocation } from "preact-iso";
import { Alert } from "../../components/molecules/alert.tsx";
import { SegmentedToggle } from "../../components/molecules/segmented-toggle.tsx";
import { useI18n } from "../../i18n/context.ts";
import { EntriesSkeletons } from "../loading/skeletons.tsx";
import { Dialogs } from "./dialogs.tsx";
import { NextPage, Rows } from "./entry-list.tsx";
import { FilterBar } from "./filter-bar.tsx";
import { cleared, type Filters, hrefOf, readFilters, switchTab } from "./filters.ts";
import type { Choices, Item } from "./requests.ts";
import { Empty, Failed } from "./states.tsx";
import { useDialogs } from "./use-dialogs.ts";
import { type Listing, useEntries } from "./use-entries.ts";
import { type Names, useNames } from "./use-names.ts";

const noNames: Names = { accounts: [], places: [], sources: [], tags: [] };

interface Props {
  revision: number;
  onAdd: () => void;
}

// Read from the address, written back to it: a link and a reload give the same list.
function useFilters() {
  const { url, route } = useLocation();
  const filters = readFilters(new URL(url, "http://local").searchParams);
  const change = (next: Filters): void => route(hrefOf(next), true);
  return [filters, change] as const;
}

interface BodyProps {
  entries: ReturnType<typeof useEntries>;
  names: ReturnType<typeof useNames>;
  choices: Choices;
  onAdd: () => void;
  onClear: () => void;
  tab: Filters["tab"];
}

function Body({ entries, names, choices, onAdd, onClear, tab }: BodyProps): VNode {
  const { listing, more, loadMore } = entries;
  const { known } = names;
  if (listing.status === "failed" || known.status === "failed") {
    const retry = (): void => {
      entries.retry();
      names.retry();
    };
    return <Failed tab={tab} onRetry={retry} />;
  }
  if (listing.status === "loading" || known.status !== "ready") {
    return <EntriesSkeletons />;
  }
  if (listing.items.length === 0) {
    return <Empty tab={tab} recorded={listing.recorded} onAdd={onAdd} onClear={onClear} />;
  }
  return (
    <>
      <Rows
        items={listing.items}
        transfers={tab === "transfers"}
        names={known.names}
        choices={choices}
      />
      {listing.next === null ? null : (
        <NextPage more={more} transfers={tab === "transfers"} onMore={loadMore} />
      )}
    </>
  );
}

// What had the focus may be gone once a dialog did its work, then or when the list is read again:
// give it to the heading.
function useKeptFocus(after: number, listing: Listing) {
  const heading = useRef<HTMLHeadingElement>(null);
  // biome-ignore-start lint/correctness/useExhaustiveDependencies: a new list may drop the row
  useEffect(() => {
    if (after > 0 && document.activeElement === document.body) {
      heading.current?.focus();
    }
  }, [after, listing]);
  // biome-ignore-end lint/correctness/useExhaustiveDependencies: a new list may drop the row
  return heading;
}

// The choices of a row, naming the entry as the row does.
function choicesOf(
  dialogs: ReturnType<typeof useDialogs>,
  names: Names,
  t: ReturnType<typeof useI18n>["t"],
): Choices {
  const named = (list: Names["places"], id: string): string =>
    list.find((item) => item.id === id)?.name ?? "";
  const nameOf = (entry: Item): string => {
    if (entry.type === "transfer") {
      const from = named(names.accounts, entry.sourceAccountId);
      return t("transfers.name", { from, to: named(names.accounts, entry.destinationAccountId) });
    }
    return entry.type === "expense"
      ? named(names.places, entry.placeId)
      : named(names.sources, entry.sourceId);
  };
  return {
    onAmend: (entry) => dialogs.setOpen({ kind: "amend", entry, name: nameOf(entry) }),
    onVoid: (entry) => dialogs.setOpen({ kind: "void", entry, name: nameOf(entry) }),
    onRefund: (entry) =>
      dialogs.setOpen({ kind: "refund", expenseId: entry.id, name: nameOf(entry) }),
  };
}

function Tabs({ tab, onChange }: { tab: Filters["tab"]; onChange: (tab: Filters["tab"]) => void }) {
  const { t } = useI18n();
  return (
    <div class="w-fit">
      <SegmentedToggle
        label={t("transfers.tabs")}
        hideLabel={true}
        options={[
          { value: "entries", label: t("nav.entries") },
          { value: "transfers", label: t("transfers.tab") },
        ]}
        value={tab}
        onChange={onChange}
      />
    </div>
  );
}

function EntriesPage({ revision, onAdd }: Props): VNode {
  const { t } = useI18n();
  const [filters, change] = useFilters();
  const [gone, setGone] = useState(false);
  const entries = useEntries(filters, revision);
  const names = useNames(revision);
  const dialogs = useDialogs();
  const heading = useKeptFocus(dialogs.done, entries.listing);
  const listed = names.known.status === "ready" ? names.known.names : noNames;
  const choices = choicesOf(dialogs, listed, t);
  const filter = (next: Filters): void => {
    setGone(false);
    change(next);
  };
  const changed = (): void => {
    entries.refresh();
    names.refresh();
  };
  return (
    <div class="relative flex min-h-full flex-col gap-3 p-4 md:gap-4 md:p-8">
      <h1
        ref={heading}
        tabIndex={-1}
        class="sr-only text-text-primary outline-none md:not-sr-only md:text-title"
      >
        {t("nav.entries")}
      </h1>
      <Tabs tab={filters.tab} onChange={(tab): void => filter(switchTab(filters, tab))} />
      <FilterBar filters={filters} names={listed} onChange={filter} />
      {gone ? (
        <Alert
          kind="error"
          message={t(
            filters.tab === "transfers" ? "transfers.voided_elsewhere" : "entries.voided_elsewhere",
          )}
        />
      ) : null}
      <Body
        entries={entries}
        names={names}
        choices={choices}
        onAdd={onAdd}
        onClear={(): void => filter({ ...cleared, tab: filters.tab })}
        tab={filters.tab}
      />
      <Dialogs
        dialogs={dialogs}
        onChanged={changed}
        onVoidedElsewhere={(): void => setGone(true)}
      />
    </div>
  );
}

export { EntriesPage };
