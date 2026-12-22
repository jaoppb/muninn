// What a person chose about the app. The store is a port: a server adapter can replace this one
// when the API gains a preferences endpoint.
import { isLocale, type Locale } from "../i18n/locale.ts";

interface Preferences {
  locale?: Locale;
}

interface PreferencesStore {
  load: () => Preferences;
  save: (preferences: Preferences) => void;
}

const key = "muninn.preferences";

function parse(text: string): Preferences {
  const value: unknown = JSON.parse(text);
  if (typeof value === "object" && value !== null && "locale" in value && isLocale(value.locale)) {
    return { locale: value.locale };
  }
  return {};
}

// A browser may refuse storage (private mode, quota, blocked site data) or hold damaged text. The
// choice then lasts only as long as the page.
function browserStore(storage: () => Storage): PreferencesStore {
  return {
    load(): Preferences {
      try {
        return parse(storage().getItem(key) ?? "{}");
      } catch {
        return {};
      }
    },
    save(preferences): void {
      try {
        storage().setItem(key, JSON.stringify(preferences));
      } catch (error) {
        console.error(error);
      }
    },
  };
}

export { browserStore, type Preferences, type PreferencesStore };
