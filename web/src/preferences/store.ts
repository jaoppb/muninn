// What a person chose about the app. The store is a port: a server adapter can replace this one
// when the API gains a preferences endpoint.
import { isLocale, type Locale } from "../i18n/locale.ts";
import { isTheme, type Theme } from "../theme/theme.ts";

// The method of the last saved entry of each kind.
interface Methods {
  expense?: string;
  income?: string;
}

interface Preferences {
  locale?: Locale;
  theme?: Theme;
  // The bank account of the last saved entry.
  account?: string;
  // The card of the last expense on a card.
  card?: string;
  methods?: Methods;
}

interface PreferencesStore {
  load: () => Preferences;
  save: (preferences: Preferences) => void;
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
  if ("income" in value && typeof value.income === "string") {
    methods.income = value.income;
  }
  return methods;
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

export { browserStore, type Methods, type Preferences, type PreferencesStore };
