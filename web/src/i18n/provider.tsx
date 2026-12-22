import type { ComponentChildren, VNode } from "preact";
import { useEffect, useMemo, useState } from "preact/hooks";
import type { PreferencesStore } from "../preferences/store.ts";
import { catalogs } from "./catalogs/all.ts";
import type { en } from "./catalogs/en.ts";
import { type I18n, I18nContext } from "./context.ts";
import { browserLocale, type Locale } from "./locale.ts";
import { translator } from "./translate.ts";

interface Props {
  store: PreferencesStore;
  // The signed-in user's locale, once the session is known.
  userLocale?: Locale;
  children: ComponentChildren;
}

// A choice saved on this device wins, then the user's locale, then the browser's.
function LocaleProvider({ store, userLocale, children }: Props): VNode {
  const [chosen, setChosen] = useState(() => store.load().locale);
  const locale = chosen ?? userLocale ?? browserLocale(navigator.language);
  useEffect(() => {
    document.documentElement.lang = locale;
  }, [locale]);
  const value = useMemo<I18n>(
    () => ({
      locale,
      t: translator<typeof en>(catalogs[locale], locale),
      setLocale(next): void {
        store.save({ ...store.load(), locale: next });
        setChosen(next);
      },
    }),
    [locale, store],
  );
  return <I18nContext.Provider value={value}>{children}</I18nContext.Provider>;
}

export { LocaleProvider };
