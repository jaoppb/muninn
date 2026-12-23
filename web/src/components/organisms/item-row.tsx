// The Figma `Item row`: a managed item with its icon, name and actions.
import type { VNode } from "preact";
import { ItemIcon } from "../atoms/item-icon.tsx";
import type { IconKey, ItemKind } from "../shared/icon-catalogue.ts";
import type { Action } from "../types.ts";
import { ActionMenu } from "./action-menu.tsx";

interface Props {
  kind: ItemKind;
  name: string;
  icon: IconKey | null;
  archived: boolean;
  actions: readonly Action[];
}

function ItemRow({ kind, name, icon, archived, actions }: Props): VNode {
  return (
    <div
      class={`flex min-h-16 items-center gap-3 rounded-md border px-4 py-2 ${archived ? "border-transparent bg-bg-subtle text-text-secondary" : "border-border-default bg-bg-surface text-text-primary"}`}
    >
      <ItemIcon kind={kind} icon={icon} raised={archived} faded={archived} />
      <span class="min-w-0 flex-1 break-words text-body">{name}</span>
      <ActionMenu name={name} actions={actions} />
    </div>
  );
}

export { ItemRow };
