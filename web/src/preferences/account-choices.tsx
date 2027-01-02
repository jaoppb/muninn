import type { ComponentChildren, VNode } from "preact";
import { useRef } from "preact/hooks";
import { I18nContext, useI18n } from "../i18n/context.ts";
import type { Locale } from "../i18n/locale.ts";
import { failureMessage } from "../screens/messages.ts";
import { useNotify } from "../screens/use-toasts.ts";
import { ThemeContext, useTheme } from "../theme/context.ts";
import type { Theme } from "../theme/theme.ts";
import { useAccount } from "./account-context.ts";
import type { Chosen } from "./store.ts";

// For the signed-in screens: a switch of language or theme is also saved to the account.
function AccountChoices({ children }: { children: ComponentChildren }): VNode {
  const account = useAccount();
  const notify = useNotify();
  const i18n = useI18n();
  const theme = useTheme();
  // A failure is told in the language shown when it arrives.
  const t = useRef(i18n.t);
  t.current = i18n.t;
  const save = async (chosen: Chosen): Promise<void> => {
    const failure = await account.choose(chosen);
    if (failure !== undefined) {
      notify({ failure: failureMessage(failure, t.current) });
    }
  };
  const words = {
    ...i18n,
    setLocale: (value: Locale): void => {
      save({ name: "locale", value });
    },
  };
  const colours = {
    ...theme,
    setTheme: (value: Theme): void => {
      save({ name: "theme", value });
    },
  };
  return (
    <I18nContext.Provider value={words}>
      <ThemeContext.Provider value={colours}>{children}</ThemeContext.Provider>
    </I18nContext.Provider>
  );
}

export { AccountChoices };
