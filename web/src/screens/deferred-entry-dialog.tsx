// The entry dialog, fetched on first use: it opens at once and can be closed while it loads.
import type { ComponentChildren, VNode } from "preact";
import { Button } from "../components/atoms/button.tsx";
import { LoadingRegion, SkeletonRow } from "../components/atoms/skeleton.tsx";
import { Alert } from "../components/molecules/alert.tsx";
import { Dialog } from "../components/organisms/dialog.tsx";
import { useI18n } from "../i18n/context.ts";
import { Deferred } from "./deferred.tsx";
import type { EntryDialogProps } from "./entry/props.ts";
import { titleOf } from "./entry/title.ts";
import { useModules } from "./modules.ts";

const bones = ["1", "2", "3", "4"];

function Waiting({ props, children }: { props: EntryDialogProps; children: ComponentChildren }) {
  const { t } = useI18n();
  return (
    <Dialog title={t(titleOf(props.amend))} onClose={props.onClose}>
      <div class="flex flex-col gap-3">{children}</div>
      {props.toasts}
    </Dialog>
  );
}

function Skeleton(): VNode {
  return (
    <LoadingRegion>
      {bones.map((bone) => (
        <SkeletonRow key={bone} />
      ))}
    </LoadingRegion>
  );
}

function Failed({ onRetry }: { onRetry: () => void }): VNode {
  const { t } = useI18n();
  return (
    <>
      <Alert kind="error" message={t("entry.load_failed")} />
      <Button onClick={onRetry}>{t("common.retry")}</Button>
    </>
  );
}

function DeferredEntryDialog(props: EntryDialogProps): VNode {
  const { chunks } = useModules();
  return (
    <Deferred
      chunk={chunks.entry}
      pending={
        <Waiting props={props}>
          <Skeleton />
        </Waiting>
      }
      failed={(retry): VNode => (
        <Waiting props={props}>
          <Failed onRetry={retry} />
        </Waiting>
      )}
    >
      {(EntryDialog): VNode => <EntryDialog {...props} />}
    </Deferred>
  );
}

export { DeferredEntryDialog };
