// The accounts as cards, open ones first, with the states that have no card.
import type { VNode } from "preact";
import { Button } from "../../components/atoms/button.tsx";
import { LoadingRegion, SkeletonCard } from "../../components/atoms/skeleton.tsx";
import { AccountCard } from "../../components/molecules/account-card.tsx";
import { StatePanel } from "../../components/organisms/state-panel.tsx";
import { useI18n } from "../../i18n/context.ts";
import { type Account, shownColor, shownIcon } from "./requests.ts";
import type { Choices } from "./use-overlay.ts";

const grid = "grid gap-3 md:grid-cols-2 md:gap-4 lg:grid-cols-3";
// As many as the frames draw: six from 768px up, four below.
const bones = ["1", "2", "3", "4", "5", "6"];
const narrowBones = 4;

function Skeletons(): VNode {
  return (
    <LoadingRegion>
      <div class={grid}>
        {bones.map((bone, index) => (
          <div key={bone} class={index < narrowBones ? "" : "hidden md:block"}>
            <SkeletonCard />
          </div>
        ))}
      </div>
    </LoadingRegion>
  );
}

// The empty and error states sit in the middle of a wide page.
function Panel({ children }: { children: VNode }): VNode {
  return (
    <div class="flex flex-1 flex-col md:items-center md:justify-center">
      <div class="w-full md:max-w-100">{children}</div>
    </div>
  );
}

function Failed({ onRetry }: { onRetry: () => void }): VNode {
  const { t } = useI18n();
  return (
    <Panel>
      <StatePanel
        kind="error"
        title={t("account.error_title")}
        body={t("account.error_body")}
        action={{ onSelect: onRetry }}
      />
    </Panel>
  );
}

function Empty({ onOpen }: { onOpen: () => void }): VNode {
  const { t } = useI18n();
  return (
    <Panel>
      <StatePanel
        kind="empty"
        title={t("account.empty_title")}
        body={t("account.empty_body")}
        action={{ label: t("account.open"), onSelect: onOpen }}
      />
    </Panel>
  );
}

function Card({ account, choices }: { account: Account; choices: Choices }): VNode {
  const { t } = useI18n();
  // The server refuses every change to an archived account, so it offers none.
  const actions =
    account.archivedAt === null
      ? [
          { label: t("account.rename"), onSelect: () => choices.onRename(account) },
          { label: t("account.archive"), onSelect: () => choices.onArchive(account) },
        ]
      : [];
  return (
    <li class="flex flex-col *:flex-1">
      <AccountCard
        name={account.name}
        institution={account.bank.name}
        icon={shownIcon(account)}
        color={shownColor(account)}
        balance={account.balance}
        archived={account.archivedAt !== null}
        actions={actions}
      />
    </li>
  );
}

function Cards({ accounts, choices }: { accounts: readonly Account[]; choices: Choices }): VNode {
  return (
    <ul class={grid}>
      {accounts.map((account) => (
        <Card key={account.id} account={account} choices={choices} />
      ))}
    </ul>
  );
}

function AccountSet(props: { accounts: readonly Account[]; choices: Choices }): VNode {
  const { t } = useI18n();
  const { accounts, choices } = props;
  const open = accounts.filter((account) => account.archivedAt === null);
  const archived = accounts.filter((account) => account.archivedAt !== null);
  return (
    <>
      <div class="flex flex-col md:absolute md:top-8 md:right-8">
        <Button variant="secondary" onClick={choices.onOpen}>
          {t("account.open")}
        </Button>
      </div>
      {open.length === 0 ? null : (
        <>
          <h2 class="sr-only">{t("account.open_heading")}</h2>
          <Cards accounts={open} choices={choices} />
        </>
      )}
      {archived.length === 0 ? null : (
        <>
          <h2 class="text-label text-text-secondary">{t("account.archived_heading")}</h2>
          <Cards accounts={archived} choices={choices} />
        </>
      )}
    </>
  );
}

export { AccountSet, Empty, Failed, Panel, Skeletons };
