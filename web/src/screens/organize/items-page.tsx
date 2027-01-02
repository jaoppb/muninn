// A management screen of the Organize section: the list, its dialogs and what they report.
import type { VNode } from "preact";
import { uuidV7 } from "../../api/uuid.ts";
import { LinkTabs } from "../../components/molecules/link-tabs.tsx";
import { useI18n } from "../../i18n/context.ts";
import { ItemsSkeletons } from "../loading/skeletons.tsx";
import { useFollowed, useKeptFocus } from "../use-page.ts";
import type { Choices, Collection } from "./collection.ts";
import { Dialogs } from "./dialogs.tsx";
import { Empty, Failed, ItemSet } from "./listing.tsx";
import { useChanges, useOverlay } from "./use-changes.ts";
import { type Items, useItems } from "./use-items.ts";

interface BodyProps {
  collection: Collection;
  items: Items;
  choices: Choices;
}

function Body({ collection, items, choices }: BodyProps): VNode {
  const { listing, load } = items;
  if (listing.status === "loading") {
    return <ItemsSkeletons />;
  }
  if (listing.status === "failed") {
    return <Failed collection={collection} onRetry={load} />;
  }
  if (listing.items.length === 0) {
    return <Empty collection={collection} onCreate={choices.onCreate} />;
  }
  return <ItemSet collection={collection} items={listing.items} choices={choices} />;
}

interface PageProps {
  collection: Collection;
  // Every collection of the section, in the order of its tabs.
  siblings: readonly Collection[];
  revision: number;
}

function ItemsPage({ collection, siblings, revision }: PageProps): VNode {
  const { t } = useI18n();
  const items = useItems(collection);
  const overlay = useOverlay();
  const changes = useChanges(collection, items, overlay);
  const heading = useKeptFocus(overlay.done);
  useFollowed(revision, items.refresh);
  const choices: Choices = {
    onCreate: () => overlay.setDialog({ kind: "create", id: uuidV7() }),
    onRename: ({ id }) => overlay.setDialog({ kind: "rename", itemId: id }),
    onChangeIcon: ({ id }) => overlay.setDialog({ kind: "icon", itemId: id }),
    onToggle: changes.toggle,
  };
  const tabs = siblings.map(({ href, words }) => ({ href, label: t(words.listed) }));
  return (
    <div class="relative flex min-h-full flex-col gap-3 p-4 md:gap-4 md:p-8">
      <h1
        ref={heading}
        tabIndex={-1}
        class="sr-only text-text-primary outline-none md:not-sr-only md:flex md:min-h-10 md:items-center md:text-title"
      >
        {t("nav.organize")}
      </h1>
      <LinkTabs label={t("nav.organize")} tabs={tabs} current={collection.href} />
      <Body collection={collection} items={items} choices={choices} />
      <Dialogs collection={collection} items={items} overlay={overlay} changes={changes} />
    </div>
  );
}

export { ItemsPage };
