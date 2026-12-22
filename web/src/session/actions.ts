// The use cases of the session, over the API and the state that holds it.
import type { Api, Failure, Schemas } from "../api/client.ts";
import type { Credentials, NewUser, Sessions } from "./context.ts";
import type { RegistrationStatus, Session } from "./session.ts";

interface State {
  readonly setSession: (next: Session | ((previous: Session) => Session)) => void;
  readonly setRegistration: (next: RegistrationStatus | undefined) => void;
}

type Actions = Omit<Sessions, "session" | "registration">;

function hasCode(failure: Failure, code: string): boolean {
  return failure.kind === "api" && failure.code === code;
}

// A session means a user exists, so what was read about signing up is out of date.
function enter(
  api: Api,
  { setSession, setRegistration }: State,
  { user, csrfToken }: Schemas["SessionResource"],
): void {
  api.setCsrfToken(csrfToken);
  setRegistration(undefined);
  setSession({ status: "signedIn", user });
}

// Reads who is signed in and keeps the CSRF token of the answer.
async function current(api: Api, state: State): Promise<Failure | undefined> {
  const outcome = await api.send((http) => http.GET("/api/v1/sessions/current"));
  if (!outcome.ok) {
    return outcome.failure;
  }
  enter(api, state, outcome.data);
  return undefined;
}

async function readRegistration(api: Api, { setRegistration }: State): Promise<boolean> {
  const outcome = await api.send((http) => http.GET("/api/v1/registration"));
  if (outcome.ok) {
    setRegistration(outcome.data.status);
  }
  return outcome.ok;
}

async function start(api: Api, state: State): Promise<void> {
  state.setSession({ status: "checking" });
  const failure = await current(api, state);
  if (failure === undefined) {
    return;
  }
  const visitor = hasCode(failure, "unauthenticated") && (await readRegistration(api, state));
  state.setSession({ status: visitor ? "anonymous" : "failed" });
}

async function signIn(api: Api, state: State, body: Credentials): Promise<Failure | undefined> {
  const outcome = await api.send((http) => http.POST("/api/v1/sessions", { body }));
  if (!outcome.ok) {
    return outcome.failure;
  }
  enter(api, state, outcome.data);
  return undefined;
}

type Registered = Awaited<ReturnType<Sessions["register"]>>;

async function register(api: Api, state: State, body: NewUser): Promise<Registered> {
  const outcome = await api.send((http) => http.POST("/api/v1/users", { body }));
  // `already_exists` is the answer to repeating a registration whose first answer was lost.
  if (!(outcome.ok || hasCode(outcome.failure, "already_exists"))) {
    return outcome.failure;
  }
  const refused = await signIn(api, state, { email: body.email, password: body.password });
  if (refused !== undefined) {
    // A user exists now: what was read before is out of date.
    state.setRegistration(undefined);
    state.setSession({ status: "anonymous", notice: refused });
    return "signInRefused";
  }
  return undefined;
}

function postSignOut(api: Api) {
  return api.send((http) => http.POST("/api/v1/sessions/current/sign-out"));
}

async function signOut(api: Api, state: State): Promise<boolean> {
  let outcome = await postSignOut(api);
  // Another tab signed in again: take its token and repeat once.
  if (!outcome.ok && hasCode(outcome.failure, "invalid_csrf_token")) {
    await current(api, state);
    outcome = await postSignOut(api);
  }
  const ended = outcome.ok || hasCode(outcome.failure, "unauthenticated");
  if (ended) {
    api.setCsrfToken(null);
    state.setSession({ status: "anonymous", notice: "signedOut" });
  }
  return ended;
}

function sessionActions(api: Api, state: State): Actions {
  return {
    restart: async () => await start(api, state),
    readRegistration: async () => await readRegistration(api, state),
    signIn: async (credentials) => await signIn(api, state, credentials),
    register: async (user) => await register(api, state, user),
    signOut: async () => await signOut(api, state),
    revalidate: async (): Promise<void> => {
      await current(api, state);
    },
  };
}

export { type State, sessionActions };
