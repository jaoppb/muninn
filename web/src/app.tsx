import type { ComponentChildren, VNode } from "preact";
import { LocationProvider } from "preact-iso";
import { type Api, createApi } from "./api/client.ts";
import { ApiContext } from "./api/context.ts";
import { ErrorBoundary } from "./error-boundary.tsx";
import { LocaleProvider } from "./i18n/provider.tsx";
import { PreferencesContext } from "./preferences/context.ts";
import { browserStore } from "./preferences/store.ts";
import { Screens } from "./screens/screens.tsx";
import { useSession } from "./session/context.ts";
import { SessionProvider } from "./session/provider.tsx";
import { ThemeProvider } from "./theme/provider.tsx";

const preferences = browserStore(() => globalThis.localStorage);
const server = createApi();

// The language follows the signed-in person unless this device has its own choice.
function UserLocale({ children }: { children: ComponentChildren }): VNode {
  const { session } = useSession();
  const locale = session.status === "signedIn" ? session.user.locale : undefined;
  return (
    <LocaleProvider store={preferences} {...(locale === undefined ? {} : { userLocale: locale })}>
      {children}
    </LocaleProvider>
  );
}

function App({ api = server }: { api?: Api }): VNode {
  return (
    <ErrorBoundary>
      <ThemeProvider store={preferences}>
        <ApiContext.Provider value={api}>
          <PreferencesContext.Provider value={preferences}>
            <SessionProvider api={api}>
              <UserLocale>
                <LocationProvider>
                  <Screens />
                </LocationProvider>
              </UserLocale>
            </SessionProvider>
          </PreferencesContext.Provider>
        </ApiContext.Provider>
      </ThemeProvider>
    </ErrorBoundary>
  );
}

export { App };
