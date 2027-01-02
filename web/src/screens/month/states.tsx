// The month with nothing to show: loading, failed and empty.
import type { VNode } from "preact";
import { StatePanel } from "../../components/organisms/state-panel.tsx";
import { useI18n } from "../../i18n/context.ts";
import { formatCalendarDate } from "../../i18n/date.ts";
import { Panel } from "../accounts/listing.tsx";

function Failed({ onRetry }: { onRetry: () => void }): VNode {
  const { t } = useI18n();
  return (
    <Panel>
      <StatePanel
        kind="error"
        title={t("month.error_title")}
        body={t("month.error_body")}
        action={{ onSelect: onRetry }}
      />
    </Panel>
  );
}

interface EmptyProps {
  month: string;
  noAccount: boolean;
  onAdd: () => void;
  onOpenAccount: () => void;
}

function Empty({ month, noAccount, onAdd, onOpenAccount }: EmptyProps): VNode {
  const { locale, t } = useI18n();
  // Inside a sentence Portuguese keeps the month lower case.
  const named = formatCalendarDate(`${month}-01`, locale, { month: "long", year: "numeric" });
  return (
    <Panel>
      {noAccount ? (
        <StatePanel
          kind="empty"
          title={t("entry.no_account_title")}
          body={t("entry.no_account_body")}
          action={{ label: t("account.open"), onSelect: onOpenAccount }}
        />
      ) : (
        <StatePanel
          kind="empty"
          title={t("month.empty_title", { month: named })}
          body={t("month.empty_body")}
          action={{ label: t("nav.add"), onSelect: onAdd }}
        />
      )}
    </Panel>
  );
}

export { Empty, Failed };
