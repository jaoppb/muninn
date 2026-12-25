// Why there is nothing to fill in: no account, or no two a transfer can join.
import type { VNode } from "preact";
import { useEffect, useRef } from "preact/hooks";
import { StatePanel } from "../../components/organisms/state-panel.tsx";
import { useI18n } from "../../i18n/context.ts";

function NoAccount({ pair, onOpen }: { pair: boolean; onOpen: () => void }): VNode {
  const { t } = useI18n();
  const panel = useRef<HTMLDivElement>(null);
  useEffect(() => {
    // Reached from the kind toggle, the focus stays on it.
    const { activeElement } = document;
    if (!(activeElement instanceof HTMLInputElement && activeElement.type === "radio")) {
      panel.current?.querySelector("button")?.focus();
    }
  }, []);
  return (
    <div ref={panel}>
      <StatePanel
        kind="empty"
        plain={true}
        title={t(pair ? "entry.no_pair_title" : "entry.no_account_title")}
        body={t(pair ? "entry.no_pair_body" : "entry.no_account_body")}
        action={{ label: t("account.open"), onSelect: onOpen }}
      />
    </div>
  );
}

export { NoAccount };
