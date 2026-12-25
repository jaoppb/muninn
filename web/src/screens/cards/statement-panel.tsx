// The statement of the chosen card, with what is done to it.
import type { VNode } from "preact";
import { useEffect, useRef, useState } from "preact/hooks";
import { Button } from "../../components/atoms/button.tsx";
import { LoadingRegion, SkeletonCard, SkeletonRow } from "../../components/atoms/skeleton.tsx";
import { Alert } from "../../components/molecules/alert.tsx";
import { useI18n } from "../../i18n/context.ts";
import { Dialogs } from "../entries/dialogs.tsx";
import { useNotify } from "../use-toasts.ts";
import type { Card } from "./requests.ts";
import { StatementDialogs } from "./statement-dialogs.tsx";
import { Header, Switcher, Totals } from "./statement-header.tsx";
import { Payments, Purchases } from "./statement-lines.tsx";
import { openNow } from "./statement-names.ts";
import { Refunds } from "./statement-refunds.tsx";
import type { Asked, Payment } from "./statement-requests.ts";
import { usePurchaseActions } from "./use-purchase-actions.ts";
import { type Found, useStatements } from "./use-statements.ts";
import { VoidPaymentDialog } from "./void-payment-dialog.tsx";

const rows = ["1", "2", "3", "4", "5"];

function Waiting(): VNode {
  return (
    <LoadingRegion>
      <SkeletonCard />
      {rows.map((row) => (
        <SkeletonRow key={row} />
      ))}
    </LoadingRegion>
  );
}

function Failed({ onRetry }: { onRetry: () => void }): VNode {
  const { t } = useI18n();
  return (
    <div class="flex flex-col items-start gap-3">
      <Alert kind="error" message={t("statement.load_failed")} />
      <Button onClick={onRetry}>{t("common.retry")}</Button>
    </div>
  );
}

interface Props {
  card: Card;
  closing: string | undefined;
  revision: number;
  onShow: (closing: string) => void;
  // The card's limit may have moved.
  onChanged: () => void;
}

interface ShownProps extends Props {
  found: Found;
  onStale: () => Promise<void>;
}

// Paying or voiding takes away the button that asked for it: the focus, then on nothing, goes to
// the statement's name.
function useKept(statement: Found["statement"]) {
  const heading = useRef<HTMLHeadingElement>(null);
  const done = useRef(false);
  // biome-ignore-start lint/correctness/useExhaustiveDependencies: the new statement drops the button
  useEffect(() => {
    if (done.current && document.activeElement === document.body) {
      heading.current?.focus();
    }
  }, [statement]);
  // biome-ignore-end lint/correctness/useExhaustiveDependencies: the new statement drops the button
  const acted = (): void => {
    done.current = true;
  };
  return { heading, acted };
}

// A closed statement still owing is paid; the open one, early, while something is left.
function payableAs({ statement, statements }: Found): "closed" | "early" | undefined {
  const { status, period, amounts } = statement;
  if (status === "closed" || status === "partly_paid") {
    return "closed";
  }
  const current = openNow(statements)?.period.closingDate === period.closingDate;
  return status === "open" && current && amounts.outstanding.minorUnits > 0 ? "early" : undefined;
}

function Shown({ found, card, onShow, onStale, onChanged }: ShownProps): VNode {
  const [asked, setAsked] = useState<Asked>();
  const [voided, setVoided] = useState<Payment>();
  const purchases = usePurchaseActions();
  const notify = useNotify();
  const { statement, statements } = found;
  const { heading, acted } = useKept(statement);
  const as = payableAs(found);
  const pay = (): void => setAsked("pay");
  const changed = (): void => {
    acted();
    // Paid off, it would no longer be the first one to show: stay on it.
    onShow(statement.period.closingDate);
    onStale();
    onChanged();
  };
  return (
    <>
      <Header
        card={card}
        payable={as === undefined ? undefined : { early: as === "early", onPay: pay }}
        switcher={
          <Switcher
            statements={statements}
            statement={statement}
            heading={heading}
            onShow={onShow}
          />
        }
        totals={<Totals statement={statement} onChangeDue={() => setAsked("due")} />}
      />
      <Purchases found={found} card={card} actionsOf={purchases.actionsOf} />
      <Refunds found={found} actionsOf={purchases.refundActionsOf} />
      <Payments found={found} onVoid={setVoided} />
      {voided === undefined ? null : (
        <VoidPaymentDialog
          seen={{ cardId: card.id, statement }}
          payment={voided}
          statements={statements}
          onClose={(): void => setVoided(undefined)}
          onVoided={(): void => {
            setVoided(undefined);
            notify("void_payment.voided_toast");
            changed();
          }}
          onStale={onStale}
        />
      )}
      <StatementDialogs
        asked={asked}
        found={found}
        card={card}
        onClose={(): void => setAsked(undefined)}
        onChanged={changed}
        onStale={onStale}
      />
      <Dialogs dialogs={purchases.dialogs} onChanged={changed} onVoidedElsewhere={changed} />
    </>
  );
}

// Keyed by card, so that nothing of another card stays.
function StatementPanel(props: Props): VNode {
  const { card, closing, revision } = props;
  const { shown, refresh, retry } = useStatements({ cardId: card.id, closing }, revision);
  if (shown.status !== "ready") {
    return shown.status === "loading" ? <Waiting /> : <Failed onRetry={retry} />;
  }
  return (
    <div class="flex min-w-0 flex-col gap-4">
      <Shown {...props} found={shown} onStale={refresh} />
    </div>
  );
}

export { StatementPanel };
