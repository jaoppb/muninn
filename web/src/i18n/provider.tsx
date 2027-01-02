import type { ComponentChildren, VNode } from "preact";
import { useEffect, useMemo } from "preact/hooks";
import { choosing, type PreferencesStore } from "../preferences/store.ts";
import { useStored } from "../preferences/use-stored.ts";
import { catalogs } from "./catalogs/all.ts";
import type { en } from "./catalogs/en.ts";
import { type I18n, I18nContext } from "./context.ts";
import { browserLocale } from "./locale.ts";
import { translator } from "./translate.ts";

interface Props {
  store: PreferencesStore;
  children: ComponentChildren;
}

// The language this device keeps, which is the account's while signed in, else the browser's.
function LocaleProvider({ store, children }: Props): VNode {
  const locale = useStored(store).locale ?? browserLocale(navigator.language);
  useEffect(() => {
    document.documentElement.lang = locale;
  }, [locale]);
  const value = useMemo<I18n>(
    () => ({
      locale,
      t: translator<typeof en>(catalogs[locale], locale),
      setLocale(next): void {
        store.save(choosing(store.load(), { name: "locale", value: next }, false));
      },
    }),
    [locale, store],
  );
  return <I18nContext.Provider value={value}>{children}</I18nContext.Provider>;
}

export { LocaleProvider };
