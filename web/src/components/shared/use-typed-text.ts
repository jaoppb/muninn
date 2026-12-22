import { useEffect, useRef, useState } from "preact/hooks";
import type { Locale } from "../../i18n/locale.ts";

interface Codec<Value> {
  parse: (text: string, locale: Locale) => Value | undefined;
  format: (value: Value, locale: Locale) => string;
}

interface Typed {
  text: string;
  locale: Locale;
}

// The text of a field that holds a parsed value. What the person typed stays, valid or not, until
// the value or the language changes from outside.
function useTypedText<Value extends string | number>(
  value: Value | undefined,
  locale: Locale,
  codec: Codec<Value>,
): [string, (text: string) => void] {
  const shown = (of: Value | undefined): string =>
    of === undefined ? "" : codec.format(of, locale);
  const [typed, setTyped] = useState<Typed>(() => ({ text: shown(value), locale }));
  const latest = useRef({ typed, codec });
  latest.current = { typed, codec };
  useEffect(() => {
    const { typed: before, codec: rules } = latest.current;
    const parsed = rules.parse(before.text, before.locale);
    const sameLanguage = before.locale === locale;
    if (sameLanguage && parsed === value) {
      return;
    }
    const next = value ?? (sameLanguage ? undefined : parsed);
    // Text that is not a value yet is left for the person to fix.
    const keep = next === undefined && parsed === undefined;
    const text = next === undefined ? "" : rules.format(next, locale);
    setTyped({ text: keep ? before.text : text, locale });
  }, [value, locale]);
  return [typed.text, (text): void => setTyped({ text, locale })];
}

export { useTypedText };
