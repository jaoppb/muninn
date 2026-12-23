// A place, source or tag created by typing its name: chosen at once, saved right away.
import { useRef } from "preact/hooks";
import type { Failure } from "../../api/client.ts";
import { useApi } from "../../api/context.ts";
import { uuidV7 } from "../../api/uuid.ts";
import { folded, type Named } from "../../components/shared/use-combobox.ts";
import type { Draft } from "./draft.ts";
import { type Catalog, createNamed } from "./requests.ts";
import type { useLists } from "./use-lists.ts";

// How a choice of each catalog enters and leaves the draft.
const choices: Record<Catalog, Choice> = {
  places: {
    choose: (_, id) => ({ placeId: id }),
    release: (draft, id) => (draft.placeId === id ? { placeId: undefined } : {}),
  },
  sources: {
    choose: (_, id) => ({ sourceId: id }),
    release: (draft, id) => (draft.sourceId === id ? { sourceId: undefined } : {}),
  },
  tags: {
    choose: (draft, id) => ({ tagIds: [...draft.tagIds, id] }),
    release: (draft, id) => ({ tagIds: draft.tagIds.filter((other) => other !== id) }),
  },
};

interface Choice {
  choose: (draft: Draft, id: string) => Partial<Draft>;
  release: (draft: Draft, id: string) => Partial<Draft>;
}

interface Settings {
  lists: ReturnType<typeof useLists>;
  change: (next: (before: Draft) => Partial<Draft>) => void;
  // `undefined` clears what the field said before.
  report: (catalog: Catalog, failure: Failure | undefined) => void;
}

function useCreate({ lists, change, report }: Settings) {
  const api = useApi();
  const pending = useRef(new Set<Promise<boolean>>());
  // The name may belong to one that was created elsewhere: take that one.
  const adopt = async (catalog: Catalog, name: string): Promise<boolean> => {
    const found = await lists.reload();
    const same = found?.[catalog].find((item) => folded(item.name) === folded(name));
    if (same !== undefined) {
      change((draft) => choices[catalog].choose(draft, same.id));
    }
    return same !== undefined;
  };
  const save = async (catalog: Catalog, item: Named): Promise<boolean> => {
    const outcome = await createNamed(api, catalog, item);
    if (outcome.ok) {
      lists.put(catalog, outcome.data);
      return true;
    }
    const { failure } = outcome;
    change((draft) => choices[catalog].release(draft, item.id));
    lists.drop(catalog, item.id);
    const taken = failure.kind === "api" && failure.code === "name_taken";
    if (taken && (await adopt(catalog, item.name))) {
      return true;
    }
    report(catalog, failure);
    return false;
  };
  const create = (catalog: Catalog, name: string): void => {
    const item = { id: uuidV7(), name };
    report(catalog, undefined);
    lists.put(catalog, item);
    change((draft) => choices[catalog].choose(draft, item.id));
    const saving = save(catalog, item);
    pending.current.add(saving);
    saving.finally(() => pending.current.delete(saving));
  };
  // `false` when one of those being saved was refused.
  const settle = async (): Promise<boolean> => {
    const saved = await Promise.all(pending.current);
    return saved.every(Boolean);
  };
  return { create, settle };
}

export { useCreate };
