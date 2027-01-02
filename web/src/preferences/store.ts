// What this device keeps about the app: the language and the theme, which also live on the account
// (see account.ts), and what the last saved entry used.
import { isLocale, type Locale } from "../i18n/locale.ts";
import { isTheme, type Theme } from "../theme/theme.ts";
import { isPrefetch, type Prefetch } from "./prefetch.ts";

// The method of the last saved expense. An income remembers none.
interface Methods {
  expense?: string;
}

// The two choices an account also holds.
type Chosen = { name: "locale"; value: Locale } | { name: "theme"; value: Theme };
type Name = Chosen["name"];

const names: readonly Name[] = ["locale", "theme"];

interface Preferences {
  locale?: Locale;
  theme?: Theme;
  // The choices that belong to an account: never uploaded to another one.
  owned?: Name[];
  prefetch?: Prefetch;
  // The bank account of the last saved entry.
  account?: string;
  // The card of the last expense on a card.
  card?: string;
  methods?: Methods;
}

interface PreferencesStore {
  load: () => Preferences;
  save: (preferences: Preferences) => void;
  // Calls `listener` after every save; returns what stops it.
  subscribe: (listener: () => void) => () => void;
}

const key = "muninn.preferences";

function methodsOf(value: unknown): Methods {
  const methods: Methods = {};
  if (typeof value !== "object" || value === null) {
    return methods;
  }
  if ("expense" in value && typeof value.expense === "string") {
    methods.expense = value.expense;
  }
  return methods;
}

// These preferences with `chosen` on the device, as an account's or as nobody's.
function choosing(preferences: Preferences, chosen: Chosen, owned: boolean): Preferences {
  const others = (preferences.owned ?? []).filter((name) => name !== chosen.name);
  return {
    ...preferences,
    ...(chosen.name === "locale" ? { locale: chosen.value } : { theme: chosen.value }),
    owned: owned ? [...others, chosen.name] : others,
  };
}

function ownedOf(value: unknown): Name[] {
  return Array.isArray(value) ? names.filter((name) => value.includes(name)) : [];
}

// Each choice is read on its own: a damaged one does not discard the other.
function parse(text: string): Preferences {
  const value: unknown = JSON.parse(text);
  if (typeof value !== "object" || value === null) {
    return {};
  }
  const preferences: Preferences = {};
  if ("locale" in value && isLocale(value.locale)) {
    preferences.locale = value.locale;
  }
  if ("theme" in value && isTheme(value.theme)) {
    preferences.theme = value.theme;
  }
  if ("owned" in value) {
    preferences.owned = ownedOf(value.owned);
  }
  if ("prefetch" in value && isPrefetch(value.prefetch)) {
    preferences.prefetch = value.prefetch;
  }
  if ("account" in value && typeof value.account === "string") {
    preferences.account = value.account;
  }
  if ("card" in value && typeof value.card === "string") {
    preferences.card = value.card;
  }
  if ("methods" in value) {
    preferences.methods = methodsOf(value.methods);
  }
  return preferences;
}

// A browser may refuse storage (private mode, quota, blocked site data) or hold damaged text. The
// choice then lasts only as long as the page.
function browserStore(storage: () => Storage): PreferencesStore {
  const listeners = new Set<() => void>();
  // What could not be written.
  let held: Preferences | undefined;
  return {
    load(): Preferences {
      try {
        return held ?? parse(storage().getItem(key) ?? "{}");
      } catch {
        return {};
      }
    },
    save(preferences): void {
      try {
        storage().setItem(key, JSON.stringify(preferences));
        held = undefined;
      } catch (error) {
        held = preferences;
        console.error(error);
      }
      for (const listener of listeners) {
        listener();
      }
    },
    subscribe(listener): () => void {
      listeners.add(listener);
      return () => listeners.delete(listener);
    },
  };
}

export {
  browserStore,
  type Chosen,
  choosing,
  type Methods,
  type Name,
  names,
  type Preferences,
  type PreferencesStore,
};
