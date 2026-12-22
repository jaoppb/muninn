import type { Locale } from "./locale.ts";
import type { Catalog, Message, Parameters, PluralMessage } from "./message.ts";

type Values = Readonly<Record<string, string | number>>;

type Translate<Source extends Catalog> = <Key extends keyof Source & string>(
  key: Key,
  ...parameters: Parameters<Source[Key]>
) => string;

const placeholder = /\{(?<name>\w+)\}/gu;

function pluralForm(message: PluralMessage, count: number, locale: Locale): string {
  const category = new Intl.PluralRules(locale).select(count);
  if (category === "one") {
    return message.one;
  }
  return category === "many" ? (message.many ?? message.other) : message.other;
}

function render(message: Message, values: Values, locale: Locale): string {
  const text =
    typeof message === "string" ? message : pluralForm(message, Number(values.count), locale);
  return text.replace(placeholder, (found, name: string) => {
    const value = values[name];
    if (typeof value === "number") {
      return new Intl.NumberFormat(locale).format(value);
    }
    return value ?? found;
  });
}

function translator<Source extends Catalog>(catalog: Catalog, locale: Locale): Translate<Source> {
  return (key, ...parameters) => render(catalog[key] ?? key, parameters[0] ?? {}, locale);
}

export { type Translate, translator };
