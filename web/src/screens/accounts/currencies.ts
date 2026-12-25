// The currencies a form offers: the server's own list, whatever the browser knows.
import { offeredCurrencies } from "../../api/currencies.ts";

const usual = "BRL";

// `chosen` is listed even when it is not offered: a record keeps the currency it was saved with.
function currencies(chosen: string): string[] {
  const listed = new Set([...offeredCurrencies, chosen]);
  listed.delete(usual);
  return [usual, ...[...listed].sort()];
}

export { currencies, usual };
