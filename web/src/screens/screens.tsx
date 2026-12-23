import type { VNode } from "preact";
import { useLayoutEffect, useRef } from "preact/hooks";
import { useLocation } from "preact-iso";
import { useSession } from "../session/context.ts";
import { destination, paths, sectionOf } from "../session/destination.ts";
import type { Session } from "../session/session.ts";
import { Loading, Unreachable } from "./boot.tsx";
import { Shell } from "./shell.tsx";
import { SignInScreen } from "./sign-in.tsx";
import { SignUpScreen } from "./sign-up.tsx";

type Known = Extract<Session, { status: "anonymous" | "signedIn" }>;

// Sends the person where they belong before anything is painted.
function useRedirect(session: Known): boolean {
  const { registration } = useSession();
  const { path, url, route } = useLocation();
  const returnTo = useRef<string | undefined>(undefined);
  const redirect = destination({
    session,
    registration,
    path,
    address: url,
    returnTo: returnTo.current,
  });
  useLayoutEffect(() => {
    if (redirect === undefined) {
      // Arrived: the return path is used up.
      if (session.status === "signedIn") {
        returnTo.current = undefined;
      }
      return;
    }
    returnTo.current = redirect.remember ?? returnTo.current;
    route(redirect.to, true);
  }, [redirect, session.status, route]);
  return redirect !== undefined;
}

function Page({ session }: { session: Known }): VNode | null {
  const { path } = useLocation();
  if (useRedirect(session)) {
    return null;
  }
  if (session.status === "signedIn") {
    return <Shell section={sectionOf(path) ?? "month"} email={session.user.email} />;
  }
  return path === paths.signUp ? <SignUpScreen /> : <SignInScreen />;
}

function Screens(): VNode {
  const { session, restart } = useSession();
  if (session.status === "checking") {
    return <Loading />;
  }
  if (session.status === "failed") {
    return <Unreachable onRetry={restart} />;
  }
  return <Page session={session} />;
}

export { Screens };
