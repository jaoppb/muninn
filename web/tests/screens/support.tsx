import { render } from "@testing-library/preact";
import { createApi } from "../../src/api/client.ts";
import { App } from "../../src/app.tsx";
import { bundled, type Modules } from "../../src/screens/modules.ts";

// A screen is tested with its parts already fetched; the loading states have tests of their own.
await Promise.all(Object.values(bundled.chunks).map((chunk) => chunk.load()));

const status = { ok: 200, created: 201, unauthorized: 401, forbidden: 403, conflict: 409 } as const;

interface Reply {
  readonly status: number;
  readonly body: unknown;
  readonly headers?: Record<string, string>;
  // Holds the reply back until this settles.
  readonly after?: Promise<void>;
}

// One reply, or one per call with the last repeated, or one made from the request.
// `unreachable` answers nothing.
type Route = Reply | Reply[] | ((request: Request) => Reply) | "unreachable";

type Routes = Record<string, Route>;

const answer = (body: unknown, code: number = status.ok): Reply => ({ status: code, body });

const refusal = (code: number, error: string, headers: Record<string, string> = {}): Reply => ({
  status: code,
  body: { code: error, params: {} },
  headers,
});

const user = { id: "1", email: "ana@example.com", locale: "en", version: 1 };
const timeZone = { chosen: null, effective: "UTC", version: 0 };

// What an account that never chose anything answers with.
const preferences = {
  locale: { chosen: null, effective: "en", version: 0 },
  theme: { chosen: null, effective: "system", version: 0 },
  timeZone: { ...timeZone, default: "UTC" },
};
const session = { user, csrfToken: "csrf-secret", preferences };

const chosenPortuguese = { chosen: "pt-BR", effective: "pt-BR", version: 1 };
const portugueseSession = { ...session, preferences: { ...preferences, locale: chosenPortuguese } };

const signedOut = (registration: "setup" | "open" | "closed" = "open"): Routes => ({
  "GET /sessions/current": refusal(status.unauthorized, "unauthenticated"),
  "GET /registration": answer({ status: registration }),
});

const signedIn = (): Routes => ({ "GET /sessions/current": answer(session) });

// The method and path below the API base. A request outside the base matches no route.
function keyOf({ method, url }: Request): string {
  const { pathname } = new URL(url);
  const below = pathname.startsWith("/api/v1/")
    ? pathname.slice("/api/v1".length)
    : `outside the API: ${pathname}`;
  return `${method} ${below}`;
}

// The app over a server that answers from `routes`, opened at `path`.
function open(path: string, routes: Routes, modules: Modules = bundled) {
  globalThis.history.pushState(null, "", path);
  const requests: Request[] = [];
  const api = createApi({
    origin: "https://muninn.test",
    fetch: (request) => {
      requests.push(request.clone());
      const key = keyOf(request);
      const route = routes[key];
      const reply = Array.isArray(route) && route.length > 1 ? route.shift() : route;
      const chosen = Array.isArray(reply) ? reply[0] : reply;
      const found = typeof chosen === "function" ? chosen(request) : chosen;
      if (found === undefined || found === "unreachable") {
        return Promise.reject(new TypeError(`no answer to ${key}`));
      }
      const headers = found.headers ?? {};
      const response = new Response(JSON.stringify(found.body), { status: found.status, headers });
      return (found.after ?? Promise.resolve()).then(() => response);
    },
  });
  const sent = (key: string) => requests.filter((request) => keyOf(request) === key);
  return { ...render(<App api={api} modules={modules} />), requests, sent };
}

export {
  answer,
  open,
  portugueseSession,
  preferences,
  type Reply,
  type Routes,
  refusal,
  session,
  signedIn,
  signedOut,
  status,
  user,
};
