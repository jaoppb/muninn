// The place, source and tag pickers of the entry form, searched on the server.
import type { VNode } from "preact";
import { ItemIcon } from "../../components/atoms/item-icon.tsx";
import { EntityPicker } from "../../components/organisms/entity-picker.tsx";
import { TagPicker } from "../../components/organisms/tag-picker.tsx";
import type { Named } from "../../components/shared/use-combobox.ts";
import type { EntryForm } from "./use-entry-form.ts";
import { useSearch } from "./use-search.ts";
import { waiting } from "./waiting.ts";

function useCatalog(state: EntryForm, catalog: "places" | "sources" | "tags") {
  const { lists, creating } = state;
  return useSearch({
    catalog,
    known: lists.lists[catalog],
    track: creating.track,
    keep: (item) => lists.keep(catalog, item),
  });
}

const leading = {
  place: (item: Named): VNode => (
    <ItemIcon kind="place" icon={item.look?.icon} color={item.look?.color} size="cell" />
  ),
  source: (item: Named): VNode => (
    <ItemIcon kind="source" icon={item.look?.icon} color={item.look?.color} size="cell" />
  ),
};

// The place of an expense or the source of an income.
function CounterpartyPicker({
  state,
  kind,
}: {
  state: EntryForm;
  kind: "place" | "source";
}): VNode {
  const { draft, lists, problems, creating } = state;
  const catalog = `${kind}s` as const;
  const key = `${kind}Id` as const;
  const found = useCatalog(state, catalog);
  return (
    <EntityPicker
      kind={kind}
      options={found.options}
      selected={lists.lists[catalog].find((item) => item.id === draft.draft[key])}
      onChange={(item): void => {
        if (item !== undefined) {
          found.picked(item.id);
        }
        draft.change(() => ({ [key]: item?.id }));
      }}
      onCreate={(name): void => creating.open(catalog, name)}
      search={found.search}
      leading={leading[kind]}
      error={problems.errors[kind]}
      disabled={waiting(state)}
    />
  );
}

function TagsPicker({ state }: { state: EntryForm }): VNode {
  const { draft, lists, problems, creating } = state;
  const { tags, status } = lists.lists;
  const found = useCatalog(state, "tags");
  return (
    <TagPicker
      options={found.options}
      selected={draft.draft.tagIds.flatMap((id) => tags.filter((tag) => tag.id === id))}
      onChange={(chosen): void => {
        for (const { id } of chosen) {
          found.picked(id);
        }
        draft.change(() => ({ tagIds: chosen.map(({ id }) => id) }));
      }}
      onCreate={(name): void => creating.open("tags", name)}
      search={found.search}
      error={problems.errors.tags}
      disabled={status === "loading" || waiting(state)}
    />
  );
}

export { CounterpartyPicker, TagsPicker };
