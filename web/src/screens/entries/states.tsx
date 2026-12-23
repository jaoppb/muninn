// The list with nothing to show: loading, failed and empty.
import type { VNode } from "preact";
import { LoadingRegion, SkeletonRow } from "../../components/atoms/skeleton.tsx";
import { StatePanel } from "../../components/organisms/state-panel.tsx";
import { useI18n } from "../../i18n/context.ts";
import { Panel } from "../accounts/listing.tsx";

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

function Failed({ onRetry }: { onRetry: () => void }): VNode {
  const { t } = useI18n();
  return (
    <Panel>
      <StatePanel
        kind="error"
        title={t("entries.error_title")}
        body={t("account.error_body")}
        action={{ onSelect: onRetry }}
      />
    </Panel>
  );
}

interface EmptyProps {
  // Whether something was recorded that the filters leave out.
  recorded: boolean;
  onAdd: () => void;
  onClear: () => void;
}

function Empty({ recorded, onAdd, onClear }: EmptyProps): VNode {
  const { t } = useI18n();
  return (
    <Panel>
      <StatePanel
        kind="empty"
        title={t(recorded ? "entries.no_match_title" : "entries.empty_title")}
        body={t(recorded ? "entries.no_match_body" : "entries.empty_body")}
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
