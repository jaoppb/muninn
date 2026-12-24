// The "Change due date" frames: this statement and no other.
import type { VNode } from "preact";
import { useState } from "preact/hooks";
import { useApi } from "../../api/context.ts";
import { Button } from "../../components/atoms/button.tsx";
import { Alert } from "../../components/molecules/alert.tsx";
import { DateField } from "../../components/molecules/date-field.tsx";
import { Dialog, DialogActions } from "../../components/organisms/dialog.tsx";
import { useI18n } from "../../i18n/context.ts";
import { failureMessage } from "../messages.ts";
import { useForm } from "../use-form.ts";
import { changeDueDate, type Seen } from "./statement-requests.ts";

interface Props {
  readonly seen: Seen;
  // The card's own due day.
  readonly day: number;
  readonly onClose: () => void;
  readonly onChanged: () => void;
  readonly onStale: () => Promise<void>;
}

function useDue({ seen, onChanged, onStale }: Props) {
  const api = useApi();
  const { t } = useI18n();
  const [date, setDate] = useState<string | undefined>(seen.statement.dueDate);
  const [error, setError] = useState<string>();
  const [alert, setAlert] = useState<string>();
  const form = useForm(async () => {
    setError(date === undefined ? t("account.date_invalid") : undefined);
    setAlert(undefined);
    if (date === undefined) {
      return false;
    }
    const outcome = await changeDueDate(api, seen, date);
    if (outcome.ok) {
      onChanged();
      return true;
    }
    const { failure } = outcome;
    if (failure.kind === "api" && failure.code === "due_date_before_closing") {
      setError(failureMessage(failure, t));
    } else {
      setAlert(failureMessage(failure, t));
      await onStale();
    }
    return false;
  });
  return { date, setDate, error, alert, form };
}

function DueDialog(props: Props): VNode {
  const { t } = useI18n();
  const { date, setDate, error, alert, form } = useDue(props);
  return (
    <Dialog title={t("statement.change_due")} onClose={props.onClose}>
      {alert === undefined ? null : <Alert kind="error" message={alert} />}
      <form ref={form.ref} noValidate={true} class="flex flex-col gap-4" onSubmit={form.onSubmit}>
        <DateField
          label={t("due.new_date")}
          value={date}
          onChange={setDate}
          error={error}
          disabled={form.busy}
        />
        <p class="text-body text-text-secondary">{t("due.note", { day: props.day })}</p>
        <DialogActions>
          <Button variant="secondary" onClick={props.onClose}>
            {t("common.cancel")}
          </Button>
          <Button type="submit" loading={form.busy}>
            {t(form.busy ? "common.saving" : "common.save")}
          </Button>
        </DialogActions>
      </form>
    </Dialog>
  );
}

export { DueDialog };
