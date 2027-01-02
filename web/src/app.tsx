import type { VNode } from "preact";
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
import { browserStore } from "./preferences/store.ts";
import { Screens } from "./screens/screens.tsx";
import { SessionProvider } from "./session/provider.tsx";
import { ThemeProvider } from "./theme/provider.tsx";

const preferences = browserStore(() => globalThis.localStorage);
const server = createApi();

function App({ api = server }: { api?: Api }): VNode {
  const account = useMemo(() => createAccount(api, preferences), [api]);
  return (
    <ErrorBoundary>
      <ThemeProvider store={preferences}>
        <LocaleProvider store={preferences}>
          <ApiContext.Provider value={api}>
            <PreferencesContext.Provider value={preferences}>
              <SessionProvider api={api}>
                <AccountContext.Provider value={account}>
                  <AccountSync api={api} />
                  <LocationProvider>
                    <Screens />
                  </LocationProvider>
                </AccountContext.Provider>
              </SessionProvider>
            </PreferencesContext.Provider>
          </ApiContext.Provider>
        </LocaleProvider>
      </ThemeProvider>
    </ErrorBoundary>
  );
}

export { App };
