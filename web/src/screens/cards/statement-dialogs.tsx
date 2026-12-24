// The dialog of the shown statement that is open, if any.
import type { VNode } from "preact";
import { useI18n } from "../../i18n/context.ts";
import { useNotify } from "../use-toasts.ts";
import { DueDialog } from "./due-dialog.tsx";
import { PayDialog } from "./pay-dialog.tsx";
import type { Card } from "./requests.ts";
import { monthBeside, monthName, statementMonth } from "./statement-names.ts";
import type { Asked } from "./statement-requests.ts";
import type { Found } from "./use-statements.ts";

interface Props {
  readonly asked: Asked | undefined;
  readonly found: Found;
  readonly card: Card;
  readonly onClose: () => void;
  // Something was done: read again.
  readonly onChanged: () => void;
  readonly onStale: () => Promise<void>;
}

function StatementDialogs(props: Props): VNode | null {
  const { asked, found, card, onClose, onChanged, onStale } = props;
  const { locale } = useI18n();
  const notify = useNotify();
  const { statement, accounts } = found;
  if (asked === undefined) {
    return null;
  }
  const seen = { cardId: card.id, statement };
  const month = statementMonth(statement.closingDate, card);
  const done = (message: "payment.paid_toast" | "due.date_saved"): void => {
    onClose();
    notify(message);
    onChanged();
  };
  if (asked === "due") {
    return (
      <DueDialog
        seen={seen}
        day={card.dueDay}
        onClose={onClose}
        onChanged={(): void => done("due.date_saved")}
        onStale={onStale}
      />
    );
  }
  const paying = accounts.filter(
    (one) => one.archivedAt === null && one.balance.currency === statement.total.currency,
  );
  return (
    <PayDialog
      seen={seen}
      accounts={paying}
      month={monthName(month, locale)}
      next={monthName(monthBeside(month, 1), locale)}
      onClose={onClose}
      onPaid={(): void => done("payment.paid_toast")}
      onStale={onStale}
    />
  );
}

export { StatementDialogs };
