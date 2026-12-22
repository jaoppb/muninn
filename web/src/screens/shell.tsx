import type { VNode } from "preact";
import { useEffect, useRef, useState } from "preact/hooks";
import { TopBar } from "../components/molecules/top-bar.tsx";
import { BottomBar } from "../components/organisms/bottom-bar.tsx";
import { Sidebar } from "../components/organisms/sidebar.tsx";
import { UserMenuButton } from "../components/organisms/user-menu.tsx";
import type { Section } from "../components/shared/navigation.ts";
import { useI18n } from "../i18n/context.ts";
import { useSession } from "../session/context.ts";
import { sectionPaths } from "../session/destination.ts";
import { AccountsPage } from "./accounts/accounts-page.tsx";

// Adding an entry arrives with its dialog (#28).
function addNothingYet(): void {
  // Nothing to open.
}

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

// The signed-in frame: navigation around the page of a section.
function Shell({ section, email }: { section: Section; email: string }): VNode {
  const { t } = useI18n();
  const menu = { email, ...useSignOut() };
  useRevalidation(section);
  const navigation = { current: section, hrefs: sectionPaths, onAdd: addNothingYet };
  return (
    <div class="flex h-dvh flex-col md:flex-row">
      <Sidebar {...navigation}>
        <UserMenuButton place="sidebar" {...menu} />
      </Sidebar>
      <TopBar title={t(`nav.${section}`)}>
        <UserMenuButton place="top-bar" {...menu} />
      </TopBar>
      <main class="min-h-0 flex-1 overflow-auto">
        {section === "accounts" ? <AccountsPage /> : <h1 class="sr-only">{t(`nav.${section}`)}</h1>}
      </main>
      <BottomBar {...navigation} />
    </div>
  );
}

export { Shell };
