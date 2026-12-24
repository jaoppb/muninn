// The Cards page with nothing to show: loading, failed and empty.
import type { VNode } from "preact";
import { LoadingRegion, SkeletonCard, SkeletonRow } from "../../components/atoms/skeleton.tsx";
import { StatePanel } from "../../components/organisms/state-panel.tsx";
import { useI18n } from "../../i18n/context.ts";
import { columns } from "./layout.ts";

const leftRows = ["1", "2"];
const rightRows = ["1", "2", "3", "4", "5"];

function Skeletons(): VNode {
  return (
    <LoadingRegion>
      <div class={columns}>
        <div class="flex flex-col gap-3">
          <SkeletonCard />
          {leftRows.map((row) => (
            <SkeletonRow key={row} />
          ))}
        </div>
        <div class="flex flex-col gap-3">
          <SkeletonCard />
          {rightRows.map((row) => (
            <SkeletonRow key={row} />
          ))}
        </div>
      </div>
    </LoadingRegion>
  );
}

// The frames centre these on a narrow page too.
function Centred({ children }: { children: VNode }): VNode {
  return (
    <div class="flex flex-1 flex-col justify-center md:items-center">
      <div class="w-full md:max-w-100">{children}</div>
    </div>
  );
}

function Failed({ onRetry }: { onRetry: () => void }): VNode {
  const { t } = useI18n();
  return (
    <Centred>
      <StatePanel
        kind="error"
        title={t("cards.error_title")}
        body={t("account.error_body")}
        action={{ onSelect: onRetry }}
      />
    </Centred>
  );
}

function Empty({ onAdd }: { onAdd: () => void }): VNode {
  const { t } = useI18n();
  return (
    <Centred>
      <StatePanel
        kind="empty"
        title={t("cards.empty_title")}
        body={t("cards.empty_body")}
        action={{ label: t("cards.add"), onSelect: onAdd }}
      />
    </Centred>
  );
}

export { Empty, Failed, Skeletons };
