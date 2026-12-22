// The languages Muninn speaks, and how one is chosen.
import type { Schemas } from "../api/client.ts";

type Locale = Schemas["LocaleTag"];

const locales: readonly Locale[] = ["en", "pt-BR"];

function isLocale(value: unknown): value is Locale {
  return locales.some((locale) => locale === value);
}

// Any Portuguese is served in Brazilian Portuguese; every other language in English.
function browserLocale(language: string): Locale {
  return language.toLowerCase().startsWith("pt") ? "pt-BR" : "en";
}

export { browserLocale, isLocale, type Locale };
