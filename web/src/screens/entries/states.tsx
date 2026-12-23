// The list with nothing to show: loading, failed and empty.
import type { VNode } from "preact";
import { LoadingRegion, SkeletonRow } from "../../components/atoms/skeleton.tsx";
import { StatePanel } from "../../components/organisms/state-panel.tsx";
import { useI18n } from "../../i18n/context.ts";
import { Panel } from "../accounts/listing.tsx";
import type { Filters } from "./filters.ts";

// As many as the frames draw: seven from 768px up, six below.
const bones = ["1", "2", "3", "4", "5", "6", "7"];
const narrowBones = 6;

function Skeletons(): VNode {
  return (
    <LoadingRegion>
      {bones.map((bone, index) => (
        <div key={bone} class={index < narrowBones ? "" : "hidden md:block"}>
          <SkeletonRow />
        </div>
      ))}
    </LoadingRegion>
  );
}

type Tab = Filters["tab"];

const texts = {
  entries: {
    error: "entries.error_title",
    emptyTitle: "entries.empty_title",
    emptyBody: "entries.empty_body",
    noMatch: "entries.no_match_title",
  },
  transfers: {
    error: "transfers.error_title",
    emptyTitle: "transfers.empty_title",
    emptyBody: "transfers.empty_body",
    noMatch: "transfers.no_match_title",
  },
} as const;

function Failed({ tab, onRetry }: { tab: Tab; onRetry: () => void }): VNode {
  const { t } = useI18n();
  return (
    <Panel>
      <StatePanel
        kind="error"
        title={t(texts[tab].error)}
        body={t("account.error_body")}
        action={{ onSelect: onRetry }}
      />
    </Panel>
  );
}

interface EmptyProps {
  tab: Tab;
  // Whether something was recorded that the filters leave out.
  recorded: boolean;
  onAdd: () => void;
  onClear: () => void;
}

function Empty({ tab, recorded, onAdd, onClear }: EmptyProps): VNode {
  const { t } = useI18n();
  return (
    <Panel>
      <StatePanel
        kind="empty"
        title={t(recorded ? texts[tab].noMatch : texts[tab].emptyTitle)}
        body={t(recorded ? "entries.no_match_body" : texts[tab].emptyBody)}
        action={
          recorded
            ? { label: t("entries.clear_filters"), onSelect: onClear }
            : { label: t("nav.add"), onSelect: onAdd }
        }
      />
    </Panel>
  );
}

export { Empty, Failed, Skeletons };
