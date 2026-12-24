// The "Archive card" frames.
import type { VNode } from "preact";
import { useApi } from "../../api/context.ts";
import { Button } from "../../components/atoms/button.tsx";
import { Alert } from "../../components/molecules/alert.tsx";
import { Dialog, DialogActions } from "../../components/organisms/dialog.tsx";
import { useI18n } from "../../i18n/context.ts";
import { type Callbacks, useChange } from "../accounts/use-change.ts";
import { useForm } from "../use-form.ts";
import { archiveCard, type Card } from "./requests.ts";

interface Props extends Callbacks<Card> {
  readonly card: Card;
  readonly onClose: () => void;
}

function ArchiveCardDialog(props: Props): VNode {
  const { card, onClose } = props;
  const api = useApi();
  const { t } = useI18n();
  const change = useChange<Card>(props, "cards.changed_elsewhere");
  const form = useForm(() => change.run(() => archiveCard(api, card)));
  return (
    <Dialog title={t("cards.archive_title")} onClose={onClose}>
      {change.alert === undefined ? null : <Alert kind="error" message={change.alert} />}
      <form ref={form.ref} class="flex flex-col gap-4" onSubmit={form.onSubmit}>
        <p class="text-body text-text-secondary">{t("cards.archive_body", { name: card.name })}</p>
        <DialogActions>
          <Button variant="secondary" onClick={onClose}>
            {t("common.cancel")}
          </Button>
          <Button type="submit" variant="danger" loading={form.busy}>
            {t(form.busy ? "cards.archiving" : "cards.archive")}
          </Button>
        </DialogActions>
      </form>
    </Dialog>
  );
}

export { ArchiveCardDialog };
