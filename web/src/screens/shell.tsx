import type { VNode } from "preact";
import { useCallback, useEffect, useRef, useState } from "preact/hooks";
import { useLocation } from "preact-iso";
import { TopBar } from "../components/molecules/top-bar.tsx";
import { BottomBar } from "../components/organisms/bottom-bar.tsx";
import { Sidebar } from "../components/organisms/sidebar.tsx";
import { UserMenuButton } from "../components/organisms/user-menu.tsx";
import type { Section } from "../components/shared/navigation.ts";
import { useI18n } from "../i18n/context.ts";
import { AccountChoices } from "../preferences/account-choices.tsx";
import { useSession } from "../session/context.ts";
import { sectionPaths } from "../session/destination.ts";
import { AccountsPage } from "./accounts/accounts-page.tsx";
import { CardsPage } from "./cards/cards-page.tsx";
import { EntriesPage } from "./entries/entries-page.tsx";
import type { Kind } from "./entry/draft.ts";
import { EntryDialog } from "./entry/entry-dialog.tsx";
import { MonthPage } from "./month/month-page.tsx";
import { OrganizePage } from "./organize/organize-page.tsx";
import { Toasts } from "./toasts.tsx";
import { NotifyContext, useToasts } from "./use-toasts.ts";

function useSignOut() {
  const { signOut } = useSession();
  const [signingOut, setSigningOut] = useState(false);
  const [signOutFailed, setSignOutFailed] = useState(false);
  const onSignOut = async (): Promise<void> => {
    setSigningOut(true);
    setSignOutFailed(false);
    const ended = await signOut();
    // Ended: the shell is gone with the session.
    if (!ended) {
      setSigningOut(false);
      setSignOutFailed(true);
    }
  };
  return { signingOut, signOutFailed, onSignOut };
}

// No call is made by an empty page, so moving between them asks whether the session lives.
function useRevalidation(section: Section): void {
  const { revalidate } = useSession();
  const shown = useRef(section);
  useEffect(() => {
    if (shown.current !== section) {
      shown.current = section;
      revalidate();
    }
  }, [section, revalidate]);
}

// The Add entry dialog: each opening is its own, so a late answer closes only the one it came from.
function useAdding() {
  const { url } = useLocation();
  const [adding, setAdding] = useState<number>();
  // Adding from the transfers starts on a transfer.
  const [start, setStart] = useState<Kind>("expense");
  const [revision, setRevision] = useState(0);
  // What a closed dialog may have created without saving an entry, such as a tag.
  const [closed, setClosed] = useState(0);
  const opened = useRef(0);
  const opener = useRef<Element | null>(null);
  const open = (): void => {
    opener.current = document.activeElement;
    const asked = new URL(url, "http://local");
    const transfers =
      asked.pathname === sectionPaths.entries && asked.searchParams.get("tab") === "transfers";
    setStart(transfers ? "transfer" : "expense");
    opened.current += 1;
    setAdding(opened.current);
  };
  const close = (which: number): void => {
    setClosed((count) => count + 1);
    setAdding((shown) => (shown === which ? undefined : shown));
  };
  // The dialog may have been replaced on the way, losing what to give the focus back to.
  useEffect(() => {
    if (adding === undefined && opener.current instanceof HTMLElement) {
      opener.current.focus();
      opener.current = null;
    }
  }, [adding]);
  const changed = useCallback((): void => setRevision((count) => count + 1), []);
  return { adding, start, revision, closed, open, close, changed };
}

interface PageProps {
  section: Section;
  revision: number;
  closed: number;
  onAdd: () => void;
}

function Page({ section, revision, closed, onAdd }: PageProps): VNode {
  if (section === "organize") {
    return <OrganizePage revision={revision + closed} />;
  }
  if (section === "month") {
    return <MonthPage revision={revision} onAdd={onAdd} />;
  }
  if (section === "cards") {
    return <CardsPage revision={revision} />;
  }
  return section === "accounts" ? (
    <AccountsPage revision={revision} />
  ) : (
    <EntriesPage revision={revision} onAdd={onAdd} />
  );
}

// The signed-in frame: navigation around the page of a section.
function Shell({ section, email }: { section: Section; email: string }): VNode {
  const { t } = useI18n();
  const menu = { email, ...useSignOut() };
  useRevalidation(section);
  const { adding, start, revision, closed, open, close, changed } = useAdding();
  const toasts = useToasts();
  const navigation = { current: section, hrefs: sectionPaths, onAdd: open };
  return (
    <NotifyContext.Provider value={toasts.notify}>
      <AccountChoices>
        <div class="flex h-dvh flex-col md:flex-row">
          <Sidebar {...navigation}>
            <UserMenuButton place="sidebar" {...menu} />
          </Sidebar>
          <TopBar title={t(`nav.${section}`)}>
            <UserMenuButton place="top-bar" organizeHref={sectionPaths.organize} {...menu} />
          </TopBar>
          <main class="min-h-0 flex-1 overflow-auto">
            <Page section={section} revision={revision} closed={closed} onAdd={open} />
          </main>
          <BottomBar {...navigation} />
          {adding === undefined ? null : (
            <EntryDialog
              key={adding}
              start={start}
              onClose={(): void => close(adding)}
              onChanged={changed}
              toasts={<Toasts {...toasts} inDialog={true} />}
            />
          )}
          <Toasts {...toasts} {...(adding === undefined ? {} : { toast: undefined })} />
        </div>
      </AccountChoices>
    </NotifyContext.Provider>
  );
}

export { Shell };
