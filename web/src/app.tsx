import type { ComponentChildren, VNode } from "preact";
import { useMemo } from "preact/hooks";
import { LocationProvider } from "preact-iso";
import { type Api, createApi } from "./api/client.ts";
import { ApiContext } from "./api/context.ts";
import { ErrorBoundary } from "./error-boundary.tsx";
import { LocaleProvider } from "./i18n/provider.tsx";
import { createAccount } from "./preferences/account.ts";
import { AccountContext } from "./preferences/account-context.ts";
import { AccountSync } from "./preferences/account-sync.tsx";
import { PreferencesContext } from "./preferences/context.ts";
import { PrefetchProvider } from "./preferences/prefetch-provider.tsx";
import { browserStore } from "./preferences/store.ts";
import { bundled, type Modules, ModulesContext } from "./screens/modules.ts";
import { Screens } from "./screens/screens.tsx";
import { SessionProvider } from "./session/provider.tsx";
import { ThemeProvider } from "./theme/provider.tsx";

const preferences = browserStore(() => globalThis.localStorage);
const server = createApi();

// What this device remembers, for every screen.
function DeviceChoices({ children }: { children: ComponentChildren }): VNode {
  return (
    <ThemeProvider store={preferences}>
      <LocaleProvider store={preferences}>
        <PrefetchProvider store={preferences}>
          <PreferencesContext.Provider value={preferences}>{children}</PreferencesContext.Provider>
        </PrefetchProvider>
      </LocaleProvider>
    </ThemeProvider>
  );
}

// The screens of whoever is signed in, and of nobody.
function SessionScreens({ api }: { api: Api }): VNode {
  const account = useMemo(() => createAccount(api, preferences), [api]);
  return (
    <SessionProvider api={api}>
      <AccountContext.Provider value={account}>
        <AccountSync api={api} />
        <LocationProvider>
          <Screens />
        </LocationProvider>
      </AccountContext.Provider>
    </SessionProvider>
  );
}

interface Props {
  api?: Api;
  // Where the pages come from; a test passes parts that arrive late or not at all.
  modules?: Modules;
}

function App({ api = server, modules = bundled }: Props): VNode {
  return (
    <ErrorBoundary>
      <DeviceChoices>
        <ApiContext.Provider value={api}>
          <ModulesContext.Provider value={modules}>
            <SessionScreens api={api} />
          </ModulesContext.Provider>
        </ApiContext.Provider>
      </DeviceChoices>
    </ErrorBoundary>
  );
}

export { App };
