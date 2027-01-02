// The muninn API as the web app calls it: same-origin requests typed by the generated v1.d.ts, and
// every way a request can fail as a value, never a throw.
import createClient, { type Client, type Middleware } from "openapi-fetch";
import { apiBase } from "./server.ts";
import type { components, paths } from "./v1.d.ts";

type Schemas = components["schemas"];

/** A code the document lists, or one a newer server added (ADR 0017). */
type ErrorCode = Schemas["ErrorCode"] | (string & {});

type Failure =
  // The server refused the request and said why.
  | {
      readonly kind: "api";
      readonly status: number;
      readonly code: ErrorCode;
      readonly params: Readonly<Record<string, string>>;
      // The seconds a throttled request asks the client to wait (`Retry-After`).
      readonly retryAfter?: number;
    }
  // No answer arrived.
  | { readonly kind: "unreachable" }
  // An answer arrived that is not the API's, such as a proxy's HTML page.
  | { readonly kind: "invalid" };

type Outcome<Data> =
  { readonly ok: true; readonly data: Data } | { readonly ok: false; readonly failure: Failure };

interface Answer<Data> {
  readonly data?: Data;
  readonly error?: unknown;
  readonly response: Response;
}

interface Api {
  /** Makes one request and settles it: `api.send((http) => http.GET("/..."))`, a path below the API base. */
  send: <Data>(call: (http: Client<paths>) => Promise<Answer<Data>>) => Promise<Outcome<Data>>;
  /** The token that sign-in and "who am I" answer with; `null` forgets it. */
  setCsrfToken: (token: string | null) => void;
  /** Calls `listener` whenever an answer says there is no live session. */
  onSessionLost: (listener: () => void) => void;
  /**
   * Calls `listener` with the state of the person's preferences that an answer names, of the
   * requests that are not about them or the session. Returns what stops it.
   */
  onPreferencesRevision: (listener: (revision: string) => void) => () => void;
}

interface ApiOptions {
  /** Where the server is; the API base is appended to it. */
  readonly origin?: string;
  readonly fetch?: (request: Request) => Promise<Response>;
}

const unsafeMethods: ReadonlySet<string> = new Set(["POST", "PUT", "PATCH", "DELETE"]);

/** The header that names the version of a record a change saw (ADR 0017). */
function ifMatch(version: number): { "If-Match": string } {
  return { "If-Match": `"${version}"` };
}

/** The parameters of a change to one record, at the version that was seen. */
function seenParams({ id, version }: { readonly id: string; readonly version: number }) {
  return { path: { id }, header: ifMatch(version) };
}

function isTextRecord(value: unknown): value is Record<string, string> {
  return (
    typeof value === "object" &&
    value !== null &&
    Object.values(value).every((entry) => typeof entry === "string")
  );
}

function waitOf(headers: Headers): { retryAfter?: number } {
  const seconds = Number(headers.get("Retry-After") ?? Number.NaN);
  return Number.isInteger(seconds) && seconds > 0 ? { retryAfter: seconds } : {};
}

function failureOf({ status, headers }: Response, body: unknown): Failure {
  if (typeof body !== "object" || body === null) {
    return { kind: "invalid" };
  }
  const code: unknown = Reflect.get(body, "code");
  const params: unknown = Reflect.get(body, "params");
  if (typeof code !== "string" || !isTextRecord(params)) {
    return { kind: "invalid" };
  }
  return { kind: "api", status, code, params, ...waitOf(headers) };
}

async function settle<Data>(answer: Promise<Answer<Data>>): Promise<Outcome<Data>> {
  try {
    const { data, error, response } = await answer;
    if (!response.ok) {
      return { ok: false, failure: failureOf(response, error) };
    }
    // openapi-fetch leaves `data` out only for an answer without a body.
    return { ok: true, data: data as Data };
  } catch (thrown) {
    // A body that is not JSON throws a SyntaxError; everything else means no answer arrived.
    return {
      ok: false,
      failure: { kind: thrown instanceof SyntaxError ? "invalid" : "unreachable" },
    };
  }
}

function isSessionLost(failure: Failure): boolean {
  return failure.kind === "api" && failure.code === "unauthenticated";
}

// These answers already carry the preferences they name.
const carriesPreferences = /^\/(?:preferences|sessions)(?:\/|$)/u;

function createApi({ origin = location.origin, fetch }: ApiOptions = {}): Api {
  let csrfToken: string | null = null;
  let sessionLost = (): void => undefined;
  let revised = (_revision: string): void => undefined;
  const guard: Middleware = {
    onResponse({ response, schemaPath }): void {
      const revision = response.headers.get("preferences-version");
      if (revision !== null && !carriesPreferences.test(schemaPath)) {
        revised(revision);
      }
    },
    onRequest({ request }): void {
      if (!unsafeMethods.has(request.method)) {
        return;
      }
      // The server requires it even of a request without a body, such as sign-out.
      request.headers.set("Content-Type", "application/json");
      if (csrfToken !== null) {
        request.headers.set("X-CSRF-Token", csrfToken);
      }
    },
  };
  const http = createClient<paths>({
    baseUrl: `${origin}${apiBase}`,
    credentials: "same-origin",
    ...(fetch === undefined ? {} : { fetch }),
  });
  http.use(guard);
  return {
    send: async (call) => {
      const outcome = await settle(call(http));
      if (!outcome.ok && isSessionLost(outcome.failure)) {
        sessionLost();
      }
      return outcome;
    },
    onSessionLost: (listener): void => {
      sessionLost = listener;
    },
    onPreferencesRevision: (listener): (() => void) => {
      revised = listener;
      return () => {
        revised = (): void => undefined;
      };
    },
    setCsrfToken: (token): void => {
      csrfToken = token;
    },
  };
}

export type { Api, ApiOptions, ErrorCode, Failure, Outcome, Schemas };
export { createApi, ifMatch, seenParams };
