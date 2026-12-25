// The `Create "name"` row of the bank field: the new bank's name, icon and color.
import type { VNode } from "preact";
import { useState } from "preact/hooks";
import { useApi } from "../../api/context.ts";
import { uuidV7 } from "../../api/uuid.ts";
import { ItemNameDialog } from "../../components/organisms/item-name-dialog.tsx";
import type { ColorKey } from "../../components/shared/color-catalogue.ts";
import type { IconKey } from "../../components/shared/icon-catalogue.ts";
import { folded } from "../../components/shared/use-combobox.ts";
import type { Refusal } from "../../components/types.ts";
import { useI18n } from "../../i18n/context.ts";
import { failureMessage } from "../messages.ts";
import { type Bank, createBank, listBanks } from "./requests.ts";

interface Props {
  name: string;
  onClose: () => void;
  onCreated: (bank: Bank) => void;
}

function useBankCreation(onCreated: (bank: Bank) => void) {
  const api = useApi();
  const { t } = useI18n();
  // One id for the dialog, so sending twice makes one bank.
  const [id] = useState(() => uuidV7());
  return async (
    name: string,
    icon: IconKey | null,
    color: ColorKey | null,
  ): Promise<Refusal | undefined> => {
    const made = await createBank(api, { id, name: name.trim(), look: { icon, color } });
    if (made.ok) {
      onCreated(made.data);
      return;
    }
    const { failure } = made;
    const code = failure.kind === "api" ? failure.code : "";
    // The bank exists but the first answer was lost: the list has it.
    if (code === "already_exists") {
      const listed = await listBanks(api);
      // Names are unique for the person, ignoring case and accents.
      const found = listed.ok
        ? listed.data.find((bank) => folded(bank.name) === folded(name))
        : undefined;
      if (found !== undefined) {
        onCreated(found);
        return;
      }
    }
    const message = failureMessage(failure, t);
    const named = code === "name_taken" || code === "invalid_name";
    return named ? { field: message } : { alert: message };
  };
}

function NewBankDialog({ name, onClose, onCreated }: Props): VNode {
  const { t } = useI18n();
  const create = useBankCreation(onCreated);
  return (
    <ItemNameDialog
      title={t("bank.new_title")}
      initialName={name}
      kind="account"
      submit={{ label: t("bank.create"), busy: t("bank.creating") }}
      onClose={onClose}
      onSubmit={create}
    />
  );
}

export { NewBankDialog };
