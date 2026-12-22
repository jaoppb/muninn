import type { ComponentChildren, VNode } from "preact";
import { useEffect, useMemo, useState } from "preact/hooks";
import type { Api } from "../api/client.ts";
import { sessionActions } from "./actions.ts";
import { SessionContext } from "./context.ts";
import type { RegistrationStatus, Session } from "./session.ts";

interface Props {
  api: Api;
  children: ComponentChildren;
}

function SessionProvider({ api, children }: Props): VNode {
  const [session, setSession] = useState<Session>({ status: "checking" });
  const [registration, setRegistration] = useState<RegistrationStatus>();
  const actions = useMemo(() => sessionActions(api, { setSession, setRegistration }), [api]);
  useEffect(() => {
    api.onSessionLost(() => {
      setSession((previous) => {
        if (previous.status !== "signedIn") {
          return previous;
        }
        api.setCsrfToken(null);
        return { status: "anonymous", notice: "ended" };
      });
    });
    actions.restart();
  }, [api, actions]);
  const value = useMemo(
    () => ({ session, registration, ...actions }),
    [session, registration, actions],
  );
  return <SessionContext.Provider value={value}>{children}</SessionContext.Provider>;
}

export { SessionProvider };
