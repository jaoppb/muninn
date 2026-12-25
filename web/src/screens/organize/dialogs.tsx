// The dialog that is open, if any.
import type { VNode } from "preact";
import { ChangeIconDialog } from "../../components/organisms/change-icon-dialog.tsx";
import { ItemNameDialog } from "../../components/organisms/item-name-dialog.tsx";
import { useI18n } from "../../i18n/context.ts";
import type { Collection, Item } from "./collection.ts";
import type { Open, Overlay, useChanges } from "./use-changes.ts";
import type { Items } from "./use-items.ts";

interface Props {
  collection: Collection;
  items: Items;
  overlay: Overlay;
  changes: ReturnType<typeof useChanges>;
}

function Creating({ collection, overlay, changes, id }: Props & { id: string }): VNode {
  const { t } = useI18n();
  return (
    <ItemNameDialog
      title={t(collection.words.newTitle)}
      kind={collection.kind}
      submit={{ label: t("item.create"), busy: t("item.creating") }}
      onClose={overlay.close}
      onSubmit={(name, icon, color) => changes.create({ id, name, look: { icon, color } })}
    />
  );
}

function Changing(props: Props & { dialog: Open; item: Item }): VNode {
  const { collection, overlay, changes, dialog, item } = props;
  const { t } = useI18n();
  if (dialog.kind === "icon") {
    return (
      <ChangeIconDialog
        kind={collection.kind}
        item={{ name: item.name, icon: item.look.icon, color: item.look.color }}
        onClose={overlay.close}
        onSave={(icon, color) => changes.changeLook(item, icon, color)}
      />
    );
  }
  return (
    <ItemNameDialog
      title={t(collection.words.renameTitle)}
      initialName={item.name}
      submit={{ label: t("common.save"), busy: t("common.saving") }}
      onClose={overlay.close}
      onSubmit={(name) => changes.rename(item, name)}
    />
  );
}

function Dialogs(props: Props): VNode | null {
  const { dialog } = props.overlay;
  const { listing } = props.items;
  if (dialog === undefined) {
    return null;
  }
  if (dialog.kind === "create") {
    return <Creating {...props} id={dialog.id} />;
  }
  const item =
    listing.status === "ready" ? listing.items.find(({ id }) => id === dialog.itemId) : undefined;
  return item === undefined ? null : <Changing {...props} dialog={dialog} item={item} />;
}

export { Dialogs };
