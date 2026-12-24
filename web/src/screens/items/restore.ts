// A refused name that an archived item holds: the dialog offers to bring that item back.
import type { Api, Failure } from "../../api/client.ts";
import { brandFor, type Picked } from "../../components/shared/brand-aliases.ts";
import { folded } from "../../components/shared/use-combobox.ts";
import type { Refusal } from "../../components/types.ts";
import type { I18n } from "../../i18n/context.ts";
import { failureMessage } from "../messages.ts";
import { type Catalog, changeItemIcon, type Item, searchItems, unarchiveItem } from "./requests.ts";

// The item is active again; `failure` is why its icon did not follow.
type Restored = (item: Item, failure?: Failure) => Promise<void> | void;

interface Asked {
  readonly api: Api;
  readonly t: I18n["t"];
  readonly catalog: Catalog;
  readonly restored: Restored;
}

const messages = {
  places: "item.archived_place",
  sources: "item.archived_source",
  tags: "item.archived_tag",
} as const;

async function restore(asked: Asked, archived: Item, picked: Picked): Promise<Refusal | undefined> {
  const { api, t, catalog, restored } = asked;
  const active = await unarchiveItem(api, catalog, archived);
  if (!active.ok) {
    return { alert: failureMessage(active.failure, t) };
  }
  // Only a pick replaces the item's icon; without one, a brand never replaces a chosen icon.
  const { icon } = active.data;
  const wanted = picked === undefined ? (icon ?? brandFor(archived.name) ?? null) : picked;
  if (wanted === (icon ?? null)) {
    await restored(active.data);
    return undefined;
  }
  const changed = await changeItemIcon(api, catalog, active.data, wanted);
  await (changed.ok ? restored(changed.data) : restored(active.data, changed.failure));
  return undefined;
}

// The offer to restore the archived item called `name`, when there is one.
async function archivedRefusal(asked: Asked, name: string): Promise<Refusal | undefined> {
  const { api, t, catalog } = asked;
  const search = name.trim();
  const found = await searchItems(api, catalog, { archived: true, search });
  const same = found.ok
    ? found.data.find((item) => item.archived && folded(item.name) === folded(search))
    : undefined;
  return same === undefined
    ? undefined
    : { field: t(messages[catalog]), restore: (picked) => restore(asked, same, picked) };
}

export { archivedRefusal };
