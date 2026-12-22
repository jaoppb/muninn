// The languages Muninn speaks, and how one is chosen.
const locales = ["en", "pt-BR"] as const;

type Locale = (typeof locales)[number];

function isLocale(value: unknown): value is Locale {
  return locales.some((locale) => locale === value);
}

// Any Portuguese is served in Brazilian Portuguese; every other language in English.
function browserLocale(language: string): Locale {
  return language.toLowerCase().startsWith("pt") ? "pt-BR" : "en";
}

export { browserLocale, isLocale, type Locale, locales };
