// The entries: the filters kept in the address, the list they leave and what changes it.
import type { VNode } from "preact";
import { useEffect, useRef, useState } from "preact/hooks";
import { useLocation } from "preact-iso";
import { Alert } from "../../components/molecules/alert.tsx";
import { useI18n } from "../../i18n/context.ts";
import { Dialogs } from "./dialogs.tsx";
import { NextPage, Rows } from "./entry-list.tsx";
import { FilterBar } from "./filter-bar.tsx";
import { cleared, type Filters, hrefOf, readFilters } from "./filters.ts";
import type { Choices } from "./requests.ts";
import { Empty, Failed, Skeletons } from "./states.tsx";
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
}

function Body({ entries, names, choices, onAdd, onClear }: BodyProps): VNode {
  const { listing, more, loadMore } = entries;
  const { known } = names;
  if (listing.status === "failed" || known.status === "failed") {
    const retry = (): void => {
      entries.retry();
      names.retry();
    };
    return <Failed onRetry={retry} />;
  }
  if (listing.status === "loading" || known.status !== "ready") {
    return <Skeletons />;
  }
  if (listing.items.length === 0) {
    return <Empty recorded={listing.recorded} onAdd={onAdd} onClear={onClear} />;
  }
  return (
    <>
      <Rows items={listing.items} names={known.names} choices={choices} />
      {listing.next === null ? null : <NextPage more={more} onMore={loadMore} />}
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
function choicesOf(dialogs: ReturnType<typeof useDialogs>, names: Names): Choices {
  const nameOf = (entry: Parameters<Choices["onVoid"]>[0]): string => {
    const id = entry.kind === "expense" ? entry.placeId : entry.sourceId;
    const list = entry.kind === "expense" ? names.places : names.sources;
    return list.find((item) => item.id === id)?.name ?? "";
  };
  return {
    onAmend: (entry) => dialogs.setOpen({ kind: "amend", entry, name: nameOf(entry) }),
    onVoid: (entry) => dialogs.setOpen({ kind: "void", entry, name: nameOf(entry) }),
  };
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
  const choices = choicesOf(dialogs, listed);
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
      <FilterBar filters={filters} names={listed} onChange={filter} />
      {gone ? <Alert kind="error" message={t("entries.voided_elsewhere")} /> : null}
      <Body
        entries={entries}
        names={names}
        choices={choices}
        onAdd={onAdd}
        onClear={(): void => filter(cleared)}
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
