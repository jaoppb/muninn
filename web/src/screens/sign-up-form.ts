// The values of a sign-up, what is wrong with them, and sending them.

import { useState } from "preact/hooks";
import { useLocation } from "preact-iso";
import type { Failure } from "../api/client.ts";
import { uuidV7 } from "../api/uuid.ts";
import { useI18n } from "../i18n/context.ts";
import { useSession } from "../session/context.ts";
import { paths } from "../session/destination.ts";
import { failureMessage } from "./messages.ts";
import { useForm } from "./use-form.ts";

const shortestPassword = 12;

type FieldName = "token" | "email" | "password";

interface Values {
  token: string;
  email: string;
  password: string;
}

type Errors = Partial<Record<FieldName, string>>;

// The field each refusal of the server is about.
const blamed: ReadonlyMap<string, FieldName> = new Map([
  ["invalid_setup_token", "token"],
  ["invalid_email", "email"],
  ["email_taken", "email"],
  ["password_too_short", "password"],
  ["password_too_long", "password"],
  ["password_is_email", "password"],
]);

function useProblems(): (values: Values) => Errors {
  const { t } = useI18n();
  return ({ email, password }) => {
    const errors: Errors = {};
    if (email.trim() === "") {
      errors.email = t("access.email_required");
    }
    if (password === "") {
      errors.password = t("access.password_required");
    } else if ([...password].length < shortestPassword) {
      errors.password = t("error.password_too_short");
    }
    return errors;
  };
}

function useSignUp(setup: boolean) {
  const { locale, t } = useI18n();
  const { register, readRegistration } = useSession();
  const { route } = useLocation();
  const problems = useProblems();
  const [id] = useState(() => uuidV7());
  const [values, setValues] = useState<Values>({ token: "", email: "", password: "" });
  const [errors, setErrors] = useState<Errors>({});
  const [alert, setAlert] = useState<Failure>();
  const refuse = async (failure: Failure): Promise<void> => {
    const code = failure.kind === "api" ? failure.code : "";
    // The server changed since its status was read: show the screen that now applies.
    if (code === "registration_closed" || (code === "invalid_setup_token" && !setup)) {
      await readRegistration();
    }
    const field = blamed.get(code);
    if (field === undefined) {
      setAlert(failure);
    } else {
      setErrors({ [field]: failureMessage(failure, t) });
    }
  };
  const form = useForm(async () => {
    const found = problems(values);
    setErrors(found);
    setAlert(undefined);
    if (Object.keys(found).length > 0) {
      return false;
    }
    const { token, email, password } = values;
    const body = { id, email, password, locale, ...(setup ? { setupToken: token.trim() } : {}) };
    const outcome = await register(body);
    if (outcome === "signInRefused") {
      route(paths.signIn);
      return true;
    }
    if (outcome !== undefined) {
      await refuse(outcome);
    }
    return outcome === undefined;
  });
  const change = (field: FieldName) => (value: string) =>
    setValues((previous) => ({ ...previous, [field]: value }));
  return { values, change, errors, alert, form };
}

export { useSignUp };
