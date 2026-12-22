import { createContext } from "preact";
import { useContext } from "preact/hooks";
import type { en } from "./catalogs/en.ts";
import type { Locale } from "./locale.ts";
import type { Translate } from "./translate.ts";

interface I18n {
  locale: Locale;
  t: Translate<typeof en>;
  setLocale: (locale: Locale) => void;
}

const I18nContext = createContext<I18n | undefined>(undefined);

function useI18n(): I18n {
  const value = useContext(I18nContext);
  if (value === undefined) {
    throw new Error("useI18n needs a LocaleProvider");
  }
  return value;
}

export { type I18n, I18nContext, useI18n };
