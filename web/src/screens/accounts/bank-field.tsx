// The "Choose a bank" field: the person's active banks, and the way to a new one.
import type { VNode } from "preact";
import { Button } from "../../components/atoms/button.tsx";
import { ItemIcon } from "../../components/atoms/item-icon.tsx";
import { Alert } from "../../components/molecules/alert.tsx";
import { EntityPicker } from "../../components/organisms/entity-picker.tsx";
import type { Named } from "../../components/shared/use-combobox.ts";
import { useI18n } from "../../i18n/context.ts";
import { failureMessage } from "../messages.ts";
import type { useBanks } from "./use-banks.ts";

interface Props {
  banks: ReturnType<typeof useBanks>;
  chosen: string | undefined;
  onChange: (id: string | undefined) => void;
  onCreate: (name: string) => void;
  error: string | undefined;
  disabled: boolean;
}

function bankIcon(bank: Named): VNode {
  return <ItemIcon kind="account" icon={bank.look?.icon} color={bank.look?.color} size="cell" />;
}

function BankField({ banks, chosen, onChange, onCreate, error, disabled }: Props): VNode {
  const { t } = useI18n();
  const { loading, failure } = banks;
  return (
    <>
      <EntityPicker
        kind="bank"
        options={banks.banks}
        selected={banks.banks.find((bank) => bank.id === chosen)}
        onChange={(bank): void => onChange(bank?.id)}
        onCreate={onCreate}
        leading={bankIcon}
        error={error}
        disabled={disabled || loading}
      />
      {failure === undefined ? null : (
        <div class="flex flex-col items-start gap-2">
          <Alert kind="error" message={failureMessage(failure, t)} />
          <Button variant="secondary" loading={loading} onClick={banks.load}>
            {t("common.retry")}
          </Button>
        </div>
      )}
    </>
  );
}

export { BankField };
