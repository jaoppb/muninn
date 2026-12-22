// The bank accounts page: the list, its dialogs and what they report.
import type { VNode } from "preact";
import { useEffect, useRef } from "preact/hooks";
import { Toast, ToastRegion } from "../../components/molecules/toast.tsx";
import { useI18n } from "../../i18n/context.ts";
import { Dialogs } from "./dialogs.tsx";
import { AccountSet, Empty, Failed, Skeletons } from "./listing.tsx";
import { useAccounts } from "./use-accounts.ts";
import { type Choices, useOverlay } from "./use-overlay.ts";

function Body(props: { accounts: ReturnType<typeof useAccounts>; choices: Choices }): VNode {
  const { listing, load } = props.accounts;
  if (listing.status === "loading") {
    return <Skeletons />;
  }
  if (listing.status === "failed") {
    return <Failed onRetry={load} />;
  }
  if (listing.accounts.length === 0) {
    return <Empty onOpen={props.choices.onOpen} />;
  }
  return <AccountSet accounts={listing.accounts} choices={props.choices} />;
}

// What had the focus may be gone once a dialog did its work: give it to the heading.
function useKeptFocus(after: unknown) {
  const heading = useRef<HTMLHeadingElement>(null);
  useEffect(() => {
    if (after !== undefined && document.activeElement === document.body) {
      heading.current?.focus();
    }
  }, [after]);
  return heading;
}

function AccountsPage(): VNode {
  const { t } = useI18n();
  const accounts = useAccounts();
  const overlay = useOverlay();
  const heading = useKeptFocus(overlay.toast);
  const choices: Choices = {
    onOpen: () => overlay.setDialog({ kind: "open" }),
    onRename: ({ id }) => overlay.setDialog({ kind: "rename", accountId: id }),
    onArchive: ({ id }) => overlay.setDialog({ kind: "archive", accountId: id }),
  };
  return (
    <div class="relative flex min-h-full flex-col gap-3 p-4 md:gap-4 md:p-8">
      <h1
        ref={heading}
        tabIndex={-1}
        class="sr-only text-text-primary outline-none md:not-sr-only md:flex md:min-h-10 md:items-center md:text-title"
      >
        {t("nav.accounts")}
      </h1>
      <Body accounts={accounts} choices={choices} />
      <Dialogs accounts={accounts} overlay={overlay} />
      <ToastRegion>
        {overlay.toast === undefined ? null : (
          <Toast
            key={overlay.toast.count}
            kind="success"
            message={t(overlay.toast.message)}
            onDismiss={overlay.dismiss}
          />
        )}
      </ToastRegion>
    </div>
  );
}

export { AccountsPage };
