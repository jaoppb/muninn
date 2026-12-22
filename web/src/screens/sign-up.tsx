import type { VNode } from "preact";
import { useCallback, useEffect, useState } from "preact/hooks";
import { useLocation } from "preact-iso";
import { Button } from "../components/atoms/button.tsx";
import { Alert } from "../components/molecules/alert.tsx";
import { Field } from "../components/molecules/field.tsx";
import { useI18n } from "../i18n/context.ts";
import { useSession } from "../session/context.ts";
import { paths } from "../session/destination.ts";
import { AccessLayout, AccessLink } from "./access-layout.tsx";
import { Loading, Unreachable } from "./boot.tsx";
import { failureMessage } from "./messages.ts";
import { useSignUp } from "./sign-up-form.ts";

type SignUp = ReturnType<typeof useSignUp>;

function TokenField({ state }: { state: SignUp }): VNode {
  const { t } = useI18n();
  return (
    <Field
      label={t("access.token")}
      value={state.values.token}
      onChange={state.change("token")}
      error={state.errors.token}
      help={t("access.token_help")}
      input={{
        name: "setupToken",
        autocomplete: "off",
        placeholder: t("access.token_placeholder"),
        disabled: state.form.busy,
      }}
    />
  );
}

function AccountFields({ state }: { state: SignUp }): VNode {
  const { t } = useI18n();
  const disabled = state.form.busy;
  return (
    <>
      <Field
        label={t("access.email")}
        value={state.values.email}
        onChange={state.change("email")}
        error={state.errors.email}
        input={{
          type: "email",
          name: "email",
          autocomplete: "email",
          placeholder: t("access.email_placeholder"),
          disabled,
        }}
      />
      <Field
        label={t("access.password")}
        value={state.values.password}
        onChange={state.change("password")}
        error={state.errors.password}
        help={t("access.password_help")}
        input={{
          type: "password",
          name: "password",
          autocomplete: "new-password",
          placeholder: t("access.password_placeholder"),
          disabled,
        }}
      />
    </>
  );
}

function Registration({ setup }: { setup: boolean }): VNode {
  const { t } = useI18n();
  const state = useSignUp(setup);
  const { form, alert } = state;
  return (
    <AccessLayout title={t(setup ? "access.setup_title" : "access.sign_up_title")}>
      {setup ? (
        <p class="text-center text-body text-text-secondary">{t("access.setup_intro")}</p>
      ) : null}
      {alert === undefined ? null : <Alert kind="error" message={failureMessage(alert, t)} />}
      <form ref={form.ref} noValidate={true} class="flex flex-col gap-4" onSubmit={form.onSubmit}>
        {setup ? <TokenField state={state} /> : null}
        <AccountFields state={state} />
        <Button type="submit" block={true} loading={form.busy}>
          {t(form.busy ? "access.creating" : "access.create")}
        </Button>
      </form>
      {setup ? null : <AccessLink href={paths.signIn} label={t("access.have_account")} />}
    </AccessLayout>
  );
}

function Closed(): VNode {
  const { t } = useI18n();
  const { route } = useLocation();
  return (
    <AccessLayout title={t("access.closed_title")}>
      <p class="text-center text-body text-text-secondary">{t("access.closed_body")}</p>
      <Button variant="secondary" block={true} onClick={(): void => route(paths.signIn)}>
        {t("access.closed_back")}
      </Button>
    </AccessLayout>
  );
}

function SignUpScreen(): VNode {
  const { registration, readRegistration } = useSession();
  const [unreachable, setUnreachable] = useState(false);
  const read = useCallback(async (): Promise<void> => {
    setUnreachable(false);
    setUnreachable(!(await readRegistration()));
  }, [readRegistration]);
  useEffect(() => {
    if (registration === undefined) {
      read();
    }
  }, [registration, read]);
  if (registration === undefined) {
    return unreachable ? <Unreachable onRetry={read} /> : <Loading />;
  }
  return registration === "closed" ? <Closed /> : <Registration setup={registration === "setup"} />;
}

export { SignUpScreen };
