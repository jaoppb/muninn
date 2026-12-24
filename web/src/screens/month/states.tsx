// The month with nothing to show: loading, failed and empty.
import type { VNode } from "preact";
import { LoadingRegion, SkeletonCard, SkeletonRow } from "../../components/atoms/skeleton.tsx";
import { StatePanel } from "../../components/organisms/state-panel.tsx";
import { card } from "../../components/shared/classes.ts";
import { useI18n } from "../../i18n/context.ts";
import { formatCalendarDate } from "../../i18n/date.ts";
import { Panel } from "../accounts/listing.tsx";

// As many as the frames draw: three rows below 768px, two columns of four from there up.
const rows = ["1", "2", "3", "4"];
const narrowRows = 3;

function Rows({ class: extra }: { class: string }): VNode {
  return (
    <div class={`${card} flex-col gap-3 bg-bg-surface ${extra}`}>
      {rows.map((row, index) => (
        <div key={row} class={index < narrowRows ? "" : "hidden md:block"}>
          <SkeletonRow />
        </div>
      ))}
    </div>
  );
}

function Skeletons(): VNode {
  return (
    <LoadingRegion>
      <div class="grid gap-3 lg:grid-cols-3">
        <SkeletonCard />
        <SkeletonCard />
        <SkeletonCard />
      </div>
      <div class="grid gap-3 lg:grid-cols-3">
        <Rows class="flex" />
        <Rows class="hidden md:flex" />
        <Rows class="hidden md:flex" />
      </div>
      <div class="h-11 w-58 rounded-md bg-bg-subtle motion-safe:animate-pulse" />
      <div class="grid gap-3 lg:grid-cols-3">
        <Rows class="flex" />
        <Rows class="hidden md:flex" />
        <Rows class="hidden md:flex" />
      </div>
      <div class="grid gap-3 md:grid-cols-2">
        <Rows class="flex" />
        <Rows class="hidden md:flex" />
      </div>
    </LoadingRegion>
  );
}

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

export { Empty, Failed, Skeletons };
