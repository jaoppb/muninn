// The `Create "name"` row of a picker: which dialog is open and choosing what it made.
import { useRef, useState } from "preact/hooks";
import type { Failure } from "../../api/client.ts";
import { uuidV7 } from "../../api/uuid.ts";
import { useI18n } from "../../i18n/context.ts";
import type { Catalog, Item } from "../items/requests.ts";
import { failureMessage } from "../messages.ts";
import { useNotify } from "../use-toasts.ts";
import type { Draft } from "./draft.ts";
import type { useLists } from "./use-lists.ts";

// How a choice of each catalog enters the draft.
const choose: Record<Catalog, (draft: Draft, id: string) => Partial<Draft>> = {
  places: (_, id) => ({ placeId: id }),
  sources: (_, id) => ({ sourceId: id }),
  tags: (draft, id) => ({ tagIds: [...draft.tagIds.filter((other) => other !== id), id] }),
};

interface Creation {
  readonly catalog: Catalog;
  readonly id: string;
  readonly name: string;
}

interface Settings {
  lists: ReturnType<typeof useLists>;
  change: (next: (before: Draft) => Partial<Draft>) => void;
  // Clears what the field said before.
  forget: (catalog: Catalog) => void;
}

// The lookups a picker makes by itself, which saving waits for.
function useLookups() {
  const pending = useRef(new Set<Promise<unknown>>());
  const track = <Found>(lookup: Promise<Found>): Promise<Found> => {
    pending.current.add(lookup);
    lookup.finally(() => pending.current.delete(lookup));
    return lookup;
  };
  const settle = async (): Promise<void> => {
    await Promise.all(pending.current);
  };
  return { track, settle };
}

function useCreate({ lists, change, forget }: Settings) {
  const { t } = useI18n();
  const notify = useNotify();
  const [dialog, setDialog] = useState<Creation>();
  const lookups = useLookups();
  const open = (catalog: Catalog, name: string): void => {
    forget(catalog);
    setDialog({ catalog, id: uuidV7(), name });
  };
  const close = (): void => setDialog(undefined);
  const created = (catalog: Catalog, item: Item, failure?: Failure): void => {
    lists.put(catalog, item);
    change((draft) => choose[catalog](draft, item.id));
    close();
    if (failure !== undefined) {
      notify({ failure: failureMessage(failure, t) });
    }
  };
  return { dialog, open, close, created, ...lookups };
}

export { useCreate };
