import type { VNode } from "preact";
import { useState } from "preact/hooks";
import type { Failure } from "../api/client.ts";
import { Button } from "../components/atoms/button.tsx";
import { Alert } from "../components/molecules/alert.tsx";
import { Field } from "../components/molecules/field.tsx";
import { useI18n } from "../i18n/context.ts";
import { useSession } from "../session/context.ts";
import { paths } from "../session/destination.ts";
import type { Notice } from "../session/session.ts";
import { AccessLayout, AccessLink } from "./access-layout.tsx";
import { failureMessage } from "./messages.ts";
import { useForm } from "./use-form.ts";

interface Missing {
  email?: boolean;
  password?: boolean;
}

function NoticeAlert({ notice }: { notice: Notice }): VNode {
  const { t } = useI18n();
  if (typeof notice !== "string") {
    return <Alert kind="error" message={failureMessage(notice, t)} />;
  }
  const key = notice === "ended" ? "access.session_ended" : "access.signed_out";
  return <Alert kind="info" message={t(key)} />;
}

function useSignIn() {
  const { signIn } = useSession();
  const [email, setEmail] = useState("");
  const [password, setPassword] = useState("");
  const [missing, setMissing] = useState<Missing>({});
  const [failure, setFailure] = useState<Failure>();
  const form = useForm(async () => {
    const found = { email: email.trim() === "", password: password === "" };
    setMissing(found);
    setFailure(undefined);
    if (found.email || found.password) {
      return false;
    }
    const refused = await signIn({ email, password });
    setFailure(refused);
    return refused === undefined;
  });
  return { email, setEmail, password, setPassword, missing, failure, form };
}

function Fields({ state }: { state: ReturnType<typeof useSignIn> }): VNode {
  const { t } = useI18n();
  const { missing, form } = state;
  return (
    <>
      <Field
        label={t("access.email")}
        value={state.email}
        onChange={state.setEmail}
        error={missing.email ? t("access.email_required") : undefined}
        input={{
          type: "email",
          name: "email",
          autocomplete: "email",
          placeholder: t("access.email_placeholder"),
          disabled: form.busy,
        }}
      />
      <Field
        label={t("access.password")}
        value={state.password}
        onChange={state.setPassword}
        error={missing.password ? t("access.password_required") : undefined}
        input={{
          type: "password",
          name: "password",
          autocomplete: "current-password",
          placeholder: t("access.password_placeholder"),
          disabled: form.busy,
        }}
      />
    </>
  );
}

function SignInScreen(): VNode {
  const { t } = useI18n();
  const { session } = useSession();
  const state = useSignIn();
  const { form, failure } = state;
  const arrival = session.status === "anonymous" ? session.notice : undefined;
  const notice = failure ?? (form.busy ? undefined : arrival);
  return (
    <AccessLayout title={t("access.sign_in_title")}>
      {notice === undefined ? null : <NoticeAlert notice={notice} />}
      <form ref={form.ref} noValidate={true} class="flex flex-col gap-6" onSubmit={form.onSubmit}>
        <div class="flex flex-col gap-4">
          <Fields state={state} />
        </div>
        <Button type="submit" block={true} loading={form.busy}>
          {t(form.busy ? "access.signing_in" : "access.sign_in")}
        </Button>
      </form>
      <AccessLink href={paths.signUp} label={t("access.new_here")} />
    </AccessLayout>
  );
}

export { SignInScreen };
