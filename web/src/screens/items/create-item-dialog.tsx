// The `Create "name"` row of a picker: the new item's name and icon.
import type { VNode } from "preact";
import type { Failure } from "../../api/client.ts";
import { useApi } from "../../api/context.ts";
import { ItemNameDialog } from "../../components/organisms/item-name-dialog.tsx";
import type { ColorKey } from "../../components/shared/color-catalogue.ts";
import type { IconKey } from "../../components/shared/icon-catalogue.ts";
import type { Refusal } from "../../components/types.ts";
import { useI18n } from "../../i18n/context.ts";
import { failureMessage } from "../messages.ts";
import { type Catalog, createItem, type Item, readItem } from "./requests.ts";
import { archivedRefusal } from "./restore.ts";

const kinds = {
  places: { kind: "place", title: "place.new" },
  sources: { kind: "source", title: "source.new" },
  tags: { kind: "tag", title: "tag.new" },
} as const;

interface Props {
  catalog: Catalog;
  // One id for the dialog, so sending twice makes one item.
  id: string;
  name: string;
  onClose: () => void;
  // The item to choose; `failure` is why a restored one kept its old look.
  onCreated: (item: Item, failure?: Failure) => void;
}

function useCreation({ catalog, id, onCreated }: Props) {
  const api = useApi();
  const { t } = useI18n();
  return async (
    name: string,
    icon: IconKey | null,
    color: ColorKey | null,
  ): Promise<Refusal | undefined> => {
    const made = await createItem(api, catalog, { id, name: name.trim(), look: { icon, color } });
    if (made.ok) {
      onCreated(made.data);
      return;
    }
    let { failure } = made;
    const code = failure.kind === "api" ? failure.code : "";
    // The item exists but the first answer was lost.
    if (code === "already_exists") {
      const read = await readItem(api, catalog, id);
      if (read.ok) {
        onCreated(read.data);
        return;
      }
      ({ failure } = read);
    }
    const restored = { api, t, catalog, restored: onCreated };
    const offer = code === "name_taken" ? await archivedRefusal(restored, name) : undefined;
    const message = failureMessage(failure, t);
    const named = code === "name_taken" || code === "invalid_name";
    return offer ?? (named ? { field: message } : { alert: message });
  };
}

function CreateItemDialog(props: Props): VNode {
  const { catalog, name, onClose } = props;
  const { t } = useI18n();
  const create = useCreation(props);
  const { kind, title } = kinds[catalog];
  return (
    <ItemNameDialog
      title={t(title)}
      initialName={name}
      kind={kind}
      submit={{ label: t("item.create"), busy: t("item.creating") }}
      onClose={onClose}
      onSubmit={create}
    />
  );
}

export { CreateItemDialog };
