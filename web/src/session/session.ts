// Who is using the app, and what a visitor may do about signing up.
import type { Failure, Schemas } from "../api/client.ts";

type RegistrationStatus = Schemas["RegistrationResource"]["status"];

// Why the person is looking at sign-in.
type Notice = "ended" | "signedOut" | Failure;

type Session =
  | { readonly status: "checking" }
  | { readonly status: "failed" }
  | { readonly status: "anonymous"; readonly notice?: Notice }
  | {
      readonly status: "signedIn";
      readonly user: Schemas["UserResource"];
      readonly preferences: Schemas["PreferencesResource"];
    };

export type { Notice, RegistrationStatus, Session };
