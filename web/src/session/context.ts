import { createContext } from "preact";
import { useContext } from "preact/hooks";
import type { Failure, Schemas } from "../api/client.ts";
import type { RegistrationStatus, Session } from "./session.ts";

type Credentials = Schemas["SignInBody"];
type NewUser = Schemas["RegisterBody"];

interface Sessions {
  readonly session: Session;
  // `undefined` until asked: a signed-in person has no use for it.
  readonly registration: RegistrationStatus | undefined;
  // Asks again who is signed in; used when starting fails.
  readonly restart: () => Promise<void>;
  // Reads the registration status; `false` when the server cannot say.
  readonly readRegistration: () => Promise<boolean>;
  readonly signIn: (credentials: Credentials) => Promise<Failure | undefined>;
  // Registers, then signs in. A refused registration is returned; `signInRefused` means the account
  // exists and sign-in is where to say why it did not open.
  readonly register: (user: NewUser) => Promise<Failure | "signInRefused" | undefined>;
  // `false` when the session is still open.
  readonly signOut: () => Promise<boolean>;
  // Finds out that the session ended while nothing else was asked.
  readonly revalidate: () => Promise<void>;
}

const SessionContext = createContext<Sessions | undefined>(undefined);

function useSession(): Sessions {
  const value = useContext(SessionContext);
  if (value === undefined) {
    throw new Error("useSession needs a SessionProvider");
  }
  return value;
}

export { type Credentials, type NewUser, SessionContext, type Sessions, useSession };
