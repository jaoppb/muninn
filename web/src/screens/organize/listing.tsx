// The items as rows, active ones first, with the states that have no row.
import type { VNode } from "preact";
import { Button } from "../../components/atoms/button.tsx";
import { LoadingRegion, SkeletonRow } from "../../components/atoms/skeleton.tsx";
import { ItemRow } from "../../components/organisms/item-row.tsx";
import { StatePanel } from "../../components/organisms/state-panel.tsx";
import type { Action } from "../../components/types.ts";
import { useI18n } from "../../i18n/context.ts";
import { Panel } from "../accounts/listing.tsx";
import type { Choices, Collection, Item } from "./collection.ts";

// As many as the frames draw: six from 768px up, five below.
const bones = ["1", "2", "3", "4", "5", "6"];
const narrowBones = 5;

function Skeletons(): VNode {
  return (
    <LoadingRegion>
      {bones.map((bone, index) => (
        <div key={bone} class={index < narrowBones ? "" : "hidden md:block"}>
          <SkeletonRow />
        </div>
      ))}
    </LoadingRegion>
  );
}

function Failed({ collection, onRetry }: { collection: Collection; onRetry: () => void }): VNode {
  const { t } = useI18n();
  return (
    <Panel>
      <StatePanel
        kind="error"
        title={t(collection.words.errorTitle)}
        body={t(collection.words.errorBody)}
        action={{ onSelect: onRetry }}
      />
    </Panel>
  );
}

function Empty({ collection, onCreate }: { collection: Collection; onCreate: () => void }): VNode {
  const { t } = useI18n();
  return (
    <Panel>
      <StatePanel
        kind="empty"
        title={t(collection.words.emptyTitle)}
        body={t(collection.words.emptyBody)}
        action={{ label: t(collection.words.newTitle), onSelect: onCreate }}
      />
    </Panel>
  );
}

interface RowsProps {
  collection: Collection;
  label: string;
  items: readonly Item[];
  choices: Choices;
}

function Rows({ collection, label, items, choices }: RowsProps): VNode {
  const { t } = useI18n();
  const actionsOf = (item: Item): Action[] => [
    { label: t("item.rename"), onSelect: () => choices.onRename(item) },
    { label: t("item.change_icon"), onSelect: () => choices.onChangeIcon(item) },
    {
      label: t(item.archivedAt === null ? "item.archive" : "item.unarchive"),
      onSelect: () => choices.onToggle(item),
    },
  ];
  return (
    <ul aria-label={label} class="flex flex-col gap-2">
      {items.map((item) => (
        <li key={item.id}>
          <ItemRow
            kind={collection.kind}
            name={item.name}
            icon={item.look.icon}
            color={item.look.color}
            archived={item.archivedAt !== null}
            actions={actionsOf(item)}
          />
        </li>
      ))}
    </ul>
  );
}

function ItemSet(props: Omit<RowsProps, "label">): VNode {
  const { t, locale } = useI18n();
  const { collection, items, choices } = props;
  const sorted = [...items].sort((one, other) => one.name.localeCompare(other.name, locale));
  const active = sorted.filter((item) => item.archivedAt === null);
  const archived = sorted.filter((item) => item.archivedAt !== null);
  const heading = t(collection.words.archivedHeading);
  const shared = { collection, choices };
  return (
    <>
      <div class="flex flex-col md:absolute md:top-8 md:right-8">
        <Button variant="secondary" onClick={choices.onCreate}>
          {t(collection.words.newTitle)}
        </Button>
      </div>
      {active.length === 0 ? null : (
        <Rows {...shared} label={t(collection.words.listed)} items={active} />
      )}
      {archived.length === 0 ? null : (
        <>
          <h2 class="text-label text-text-secondary">{heading}</h2>
          <Rows {...shared} label={heading} items={archived} />
        </>
      )}
    </>
  );
}

export { Empty, Failed, ItemSet, Skeletons };
