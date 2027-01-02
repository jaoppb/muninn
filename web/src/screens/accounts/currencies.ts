// The currencies a form offers: the server's own list, whatever the browser knows.
import { offeredCurrencies } from "../../api/currencies.ts";
import type { Option } from "../../components/types.ts";
import type { Locale } from "../../i18n/locale.ts";

const usual = "BRL";

// `chosen` is listed even when it is not offered: a record keeps the currency it was saved with.
function currencies(chosen: string): string[] {
  const listed = new Set([...offeredCurrencies, chosen]);
  listed.delete(usual);
  return [usual, ...[...listed].sort()];
}

// Each with its name in the reader's language, which the list also searches.
function currencyOptions(chosen: string, locale: Locale): Option[] {
  const names = new Intl.DisplayNames([locale], { type: "currency" });
  return currencies(chosen).map((code) => ({ value: code, code, label: names.of(code) ?? code }));
}

export { currencies, currencyOptions, usual };
