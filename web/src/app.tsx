import type { VNode } from "preact";
import { LocationProvider, Route, Router } from "preact-iso";
import { ErrorBoundary } from "./error-boundary.tsx";
import { LocaleProvider } from "./i18n/provider.tsx";
import { browserStore } from "./preferences/store.ts";
import { ThemeProvider } from "./theme/provider.tsx";

// No screen is built yet: every address shows the empty shell.
function NoScreen(): null {
  return null;
}

const routes = [<Route key="any" default={true} component={NoScreen} />];

const preferences = browserStore(() => globalThis.localStorage);

export function App(): VNode {
  return (
    <ErrorBoundary>
      <ThemeProvider store={preferences}>
        <LocaleProvider store={preferences}>
          <LocationProvider>
            <main>
              <Router>{routes}</Router>
            </main>
          </LocationProvider>
        </LocaleProvider>
      </ThemeProvider>
    </ErrorBoundary>
  );
}
