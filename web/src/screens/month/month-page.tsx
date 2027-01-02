// The home screen: a chosen month, kept in the address.
import type { VNode } from "preact";
import { useState } from "preact/hooks";
import { useLocation } from "preact-iso";
import { MonthSwitcher } from "../../components/organisms/month-switcher.tsx";
import { useI18n } from "../../i18n/context.ts";
import { OpenDialog } from "../accounts/open-dialog.tsx";
import { MonthSkeletons } from "../loading/skeletons.tsx";
import { useNotify } from "../use-toasts.ts";
import { monthAsked, monthHref } from "./links.ts";
import { Report } from "./report.tsx";
import { Empty, Failed } from "./states.tsx";
import { useMonth } from "./use-month.ts";

interface Props {
  revision: number;
  onAdd: () => void;
}

interface BodyProps {
  month: string;
  data: ReturnType<typeof useMonth>;
  onAdd: () => void;
  onOpenAccount: () => void;
}

function Body({ month, data, onAdd, onOpenAccount }: BodyProps): VNode {
  const { listing, retry } = data;
  if (listing.status === "loading") {
    return <MonthSkeletons />;
  }
  if (listing.status === "failed") {
    return <Failed onRetry={retry} />;
  }
  if (listing.status === "empty") {
    const { noAccount } = listing;
    return <Empty {...{ month, noAccount, onAdd, onOpenAccount }} />;
  }
  return <Report report={listing.report} />;
}

// Opening the first account, from the month that has none.
function Opening({ onClose, onOpened }: { onClose: () => void; onOpened: () => void }): VNode {
  const notify = useNotify();
  const opened = (): void => {
    notify("account.opened_toast");
    onClose();
    onOpened();
  };
  return <OpenDialog onClose={onClose} onOpened={opened} onAlreadyOpen={opened} />;
}

function MonthPage({ revision, onAdd }: Props): VNode {
  const { t } = useI18n();
  const { query, route } = useLocation();
  const month = monthAsked(query.month);
  const data = useMonth(month, revision);
  const [opening, setOpening] = useState(false);
  return (
    <div class="relative flex min-h-full flex-col gap-3 p-4 md:gap-4 md:p-8">
      <h1 class="sr-only">{t("nav.month")}</h1>
      <MonthSwitcher month={month} onChange={(chosen): void => route(monthHref(chosen))} />
      <div
        key={`${month}:${data.listing.status}`}
        class="motion-fade flex flex-1 flex-col gap-3 md:gap-4"
      >
        <Body
          month={month}
          data={data}
          onAdd={onAdd}
          onOpenAccount={(): void => setOpening(true)}
        />
      </div>
      {opening ? <Opening onClose={(): void => setOpening(false)} onOpened={data.refresh} /> : null}
    </div>
  );
}

export { MonthPage };
