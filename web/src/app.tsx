import type { VNode } from "preact";
import { LocationProvider, Route, Router } from "preact-iso";
import { ErrorBoundary } from "./error-boundary.tsx";

// No screen is built yet: every address shows the empty shell.
function NoScreen(): null {
  return null;
}

const routes = [<Route key="any" default={true} component={NoScreen} />];

export function App(): VNode {
  return (
    <ErrorBoundary>
      <LocationProvider>
        <main>
          <Router>{routes}</Router>
        </main>
      </LocationProvider>
    </ErrorBoundary>
  );
}
