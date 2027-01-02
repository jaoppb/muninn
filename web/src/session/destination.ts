// Where a person belongs, from who they are and the address they asked for.
import type { Section } from "../components/shared/navigation.ts";
import type { RegistrationStatus, Session } from "./session.ts";

const paths = {
  signIn: "/sign-in",
  signUp: "/sign-up",
} as const;

// The tabs of the Organize section; the section opens on the first.
const organizePaths = {
  tags: "/organize/tags",
  places: "/organize/places",
  sources: "/organize/sources",
} as const;

const sectionPaths: Readonly<Record<Section, string>> = {
  month: "/",
  entries: "/entries",
  accounts: "/accounts",
  cards: "/cards",
  organize: organizePaths.tags,
  settings: "/settings",
};

interface Visit {
  readonly session: Extract<Session, { status: "anonymous" | "signedIn" }>;
  readonly registration: RegistrationStatus | undefined;
  readonly path: string;
  // The path with its query, when it has one to come back to.
  readonly address?: string;
  // The in-app page asked for before signing in.
  readonly returnTo: string | undefined;
}

// `to` is where to go instead; `remember` is the page to come back to after signing in.
interface Redirect {
  readonly to: string;
  readonly remember?: string;
}

function sectionOf(path: string): Section | undefined {
  if (Object.values<string>(organizePaths).includes(path)) {
    return "organize";
  }
  const found = Object.entries(sectionPaths).find(([, address]) => address === path);
  return found?.[0] as Section | undefined;
}

function isAccess(path: string): boolean {
  return path === paths.signIn || path === paths.signUp;
}

function visitorRedirect(visit: Visit): Redirect | undefined {
  const { session, registration, path, address = path } = visit;
  // On a server with no user, nothing but the setup can succeed.
  if (registration === "setup") {
    return path === paths.signUp ? undefined : { to: paths.signUp };
  }
  if (isAccess(path)) {
    return undefined;
  }
  const left = session.status === "anonymous" && session.notice === "signedOut";
  const wanted = !left && sectionOf(path) !== undefined;
  return { to: paths.signIn, ...(wanted ? { remember: address } : {}) };
}

function destination(visit: Visit): Redirect | undefined {
  if (visit.session.status === "anonymous") {
    return visitorRedirect(visit);
  }
  if (isAccess(visit.path)) {
    return { to: visit.returnTo ?? sectionPaths.month };
  }
  return sectionOf(visit.path) === undefined ? { to: sectionPaths.month } : undefined;
}

export { destination, organizePaths, paths, sectionOf, sectionPaths };
