// What a change to an item does with the server's answer, and which dialog is open.
import { useState } from "preact/hooks";
import type { Failure, Outcome } from "../../api/client.ts";
import { useApi } from "../../api/context.ts";
import type { ColorKey } from "../../components/shared/color-catalogue.ts";
import type { IconKey } from "../../components/shared/icon-catalogue.ts";
import type { Refusal } from "../../components/types.ts";
import { useI18n } from "../../i18n/context.ts";
import type { Catalog } from "../items/requests.ts";
import { archivedRefusal } from "../items/restore.ts";
import { failureMessage } from "../messages.ts";
import { type Done, useNotify } from "../use-toasts.ts";
import type { Collection, Item, NewItem } from "./collection.ts";
import type { Items } from "./use-items.ts";

type Open =
  | { readonly kind: "create"; readonly id: string }
  | { readonly kind: "rename" | "icon"; readonly itemId: string };

// What is on screen is out of date: read the list again, then the person can repeat.
const outdated: ReadonlySet<string> = new Set([
  "version_conflict",
  "precondition_failed",
  "tag_already_archived",
  "tag_not_archived",
  "place_already_archived",
  "place_not_archived",
  "source_already_archived",
  "source_not_archived",
  "not_found",
]);
const stale: ReadonlySet<string> = new Set(["version_conflict", "precondition_failed"]);
const aboutName: ReadonlySet<string> = new Set(["name_taken", "invalid_name"]);

const codeOf = (failure: Failure): string => (failure.kind === "api" ? failure.code : "");

function useRefused(words: Collection["words"], items: Items) {
  const { t } = useI18n();
  return async (failure: Failure): Promise<Refusal> => {
    const code = codeOf(failure);
    if (outdated.has(code)) {
      await items.refresh();
    }
    const message = stale.has(code) ? t(words.changed) : failureMessage(failure, t);
    return aboutName.has(code) ? { field: message } : { alert: message };
  };
}

function useOverlay() {
  const [dialog, setDialog] = useState<Open>();
  // Counts what was done, so the page can tell that something was.
  const [done, setDone] = useState(0);
  const notify = useNotify();
  // An answer may arrive after its dialog was closed, and another opened.
  const finish = (from: Open | undefined, message: Done): void => {
    setDialog((shown) => (shown === from ? undefined : shown));
    setDone((count) => count + 1);
    notify(message);
  };
  const close = (): void => setDialog(undefined);
  return { dialog, setDialog, close, done, finish };
}

type Overlay = ReturnType<typeof useOverlay>;

// A name held by an archived item of the collection can be brought back.
function useRestorable({ kind, words }: Collection, items: Items, overlay: Overlay) {
  const api = useApi();
  const { t } = useI18n();
  const notify = useNotify();
  return (name: string): Promise<Refusal | undefined> => {
    const from = overlay.dialog;
    // The kinds managed here are named as their collections.
    const catalog = `${kind}s` as Catalog;
    return archivedRefusal(
      {
        api,
        t,
        catalog,
        restored: async (item, failure) => {
          await items.put(item);
          overlay.finish(from, words.unarchived);
          if (failure !== undefined) {
            notify({ failure: failureMessage(failure, t) });
          }
        },
      },
      name,
    );
  };
}

type Run = (sent: Promise<Outcome<Item>>, done: Done) => Promise<Refusal | undefined>;

// The icon and the color are changed one after the other, each only when it differs. A color that
// is refused leaves the new icon in the list, so sending again asks for the color alone.
function useLookChange({ calls, words }: Collection, items: Items, run: Run) {
  const api = useApi();
  const refused = useRefused(words, items);
  return async (item: Item, icon: IconKey | null, color: ColorKey | null) => {
    if (color === item.look.color) {
      return run(calls.changeIcon(api, item, icon), words.iconChanged);
    }
    if (icon === item.look.icon) {
      return run(calls.changeColor(api, item, color), words.iconChanged);
    }
    const redrawn = await calls.changeIcon(api, item, icon);
    if (!redrawn.ok) {
      return refused(redrawn.failure);
    }
    await items.put(redrawn.data);
    return run(calls.changeColor(api, redrawn.data, color), words.iconChanged);
  };
}

// Each answers why it was refused, or nothing when it was done.
function useChanges(collection: Collection, items: Items, overlay: Overlay) {
  const api = useApi();
  const notify = useNotify();
  const refused = useRefused(collection.words, items);
  const restorable = useRestorable(collection, items, overlay);
  const { calls, words } = collection;
  const run = async (sent: Promise<Outcome<Item>>, done: Done): Promise<Refusal | undefined> => {
    const from = overlay.dialog;
    const outcome = await sent;
    if (!outcome.ok) {
      return refused(outcome.failure);
    }
    items.put(outcome.data);
    overlay.finish(from, done);
    return undefined;
  };
  // `already_exists` is a repeat of a create whose answer was lost: it is there.
  const create = async (item: NewItem): Promise<Refusal | undefined> => {
    const from = overlay.dialog;
    const outcome = await calls.create(api, item);
    if (!outcome.ok && codeOf(outcome.failure) !== "already_exists") {
      const taken = codeOf(outcome.failure) === "name_taken";
      return (taken ? await restorable(item.name) : undefined) ?? refused(outcome.failure);
    }
    await (outcome.ok ? items.put(outcome.data) : items.refresh());
    overlay.finish(from, words.created);
    return undefined;
  };
  // Without a dialog to say why, a toast does.
  const toggle = async (item: Item): Promise<void> => {
    const [send, done] =
      item.archivedAt === null
        ? [calls.archive, words.archived]
        : [calls.unarchive, words.unarchived];
    const refusal = await run(send(api, item), done);
    if (refusal !== undefined) {
      notify({ failure: refusal.alert ?? refusal.field ?? "" });
    }
  };
  const rename = (item: Item, name: string) => run(calls.rename(api, item, name), words.renamed);
  const changeLook = useLookChange(collection, items, run);
  return { create, rename, changeLook, toggle };
}

export { type Open, type Overlay, useChanges, useOverlay };
