// A refused name that an archived item holds: the dialog offers to bring that item back.
import type { Api, Failure, Outcome } from "../../api/client.ts";
import { brandFor, type Picked } from "../../components/shared/brand-aliases.ts";
import type { ColorKey } from "../../components/shared/color-catalogue.ts";
import { folded } from "../../components/shared/use-combobox.ts";
import type { Refusal } from "../../components/types.ts";
import type { I18n } from "../../i18n/context.ts";
import { failureMessage } from "../messages.ts";
import {
  type Catalog,
  changeItemColor,
  changeItemIcon,
  type Item,
  searchItems,
  unarchiveItem,
} from "./requests.ts";

// The item is active again; `failure` is why its icon or color did not follow.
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

// What the dialog picked; `undefined` keeps what the item has.
interface Look {
  readonly picked: Picked;
  readonly color: ColorKey | null | undefined;
}

// Only a pick replaces the item's icon; without one, a brand never replaces a chosen icon.
function redrawn(asked: Asked, item: Item, picked: Picked): Promise<Outcome<Item>> {
  const { icon } = item.look;
  const wanted = picked === undefined ? (icon ?? brandFor(item.name) ?? null) : picked;
  return wanted === (icon ?? null)
    ? Promise.resolve({ ok: true, data: item })
    : changeItemIcon(asked.api, asked.catalog, item, wanted);
}

function retinted(asked: Asked, item: Item, color: Look["color"]): Promise<Outcome<Item>> {
  return color === undefined || color === (item.look.color ?? null)
    ? Promise.resolve({ ok: true, data: item })
    : changeItemColor(asked.api, asked.catalog, item, color);
}

async function restore(asked: Asked, archived: Item, look: Look): Promise<Refusal | undefined> {
  const { api, t, catalog, restored } = asked;
  const active = await unarchiveItem(api, catalog, archived);
  if (!active.ok) {
    return { alert: failureMessage(active.failure, t) };
  }
  const drawn = await redrawn(asked, active.data, look.picked);
  if (!drawn.ok) {
    await restored(active.data, drawn.failure);
    return undefined;
  }
  const tinted = await retinted(asked, drawn.data, look.color);
  await (tinted.ok ? restored(tinted.data) : restored(drawn.data, tinted.failure));
  return undefined;
}

// The offer to restore the archived item called `name`, when there is one.
async function archivedRefusal(asked: Asked, name: string): Promise<Refusal | undefined> {
  const { api, t, catalog } = asked;
  const search = name.trim();
  const found = await searchItems(api, catalog, { archived: true, search });
  const same = found.ok
    ? found.data.find((item) => item.archivedAt !== null && folded(item.name) === folded(search))
    : undefined;
  return same === undefined
    ? undefined
    : {
        field: t(messages[catalog]),
        restore: (picked, color) => restore(asked, same, { picked, color }),
      };
}

export { archivedRefusal };
