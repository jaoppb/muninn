// The currencies an account can be opened in: every ISO 4217 code the browser knows.
const usual = "BRL";

function currencies(): string[] {
  const others = Intl.supportedValuesOf("currency").filter((code) => code !== usual);
  return [usual, ...others];
}

export { currencies, usual };
