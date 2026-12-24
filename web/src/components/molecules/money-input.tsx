import type { VNode } from "preact";
import { useI18n } from "../../i18n/context.ts";
import { currencySymbol, formatAmount, type Money, parseMoney } from "../../i18n/money.ts";
import { bare, control } from "../shared/classes.ts";
import { useTypedText } from "../shared/use-typed-text.ts";
import { FieldShell } from "./field-shell.tsx";

interface Props {
  label: string;
  currency: string;
  value: Money | undefined;
  // `undefined` while the text is not an amount; the text stays for the person to fix.
  onChange: (value: Money | undefined) => void;
  // What was typed, to tell an empty field from a wrong one.
  onText?: (text: string) => void;
  error?: string | undefined;
  disabled?: boolean;
  // Takes the focus when its dialog opens.
  initialFocus?: boolean;
}

function MoneyInput(props: Props): VNode {
  const { label, currency, value, onChange, onText, error, disabled = false, initialFocus } = props;
  const { locale } = useI18n();
  const [text, setText] = useTypedText(value?.minorUnits, locale, {
    parse: (typed, language) => parseMoney(typed, language, currency)?.minorUnits,
    format: (minorUnits, language) => formatAmount({ minorUnits, currency }, language),
  });
  return (
    <FieldShell label={label} error={error}>
      {(described): VNode => (
        <div class={control}>
          <span class="text-text-secondary">{currencySymbol(locale, currency)}</span>
          <input
            {...described}
            data-initial-focus={initialFocus}
            class={`${bare} text-amount tabular-nums`}
            inputMode="decimal"
            placeholder={formatAmount({ minorUnits: 0, currency }, locale)}
            value={text}
            disabled={disabled}
            onInput={(event): void => {
              setText(event.currentTarget.value);
              onText?.(event.currentTarget.value);
              onChange(parseMoney(event.currentTarget.value, locale, currency));
            }}
            onBlur={(): void => {
              const parsed = parseMoney(text, locale, currency);
              if (parsed !== undefined) {
                setText(formatAmount(parsed, locale));
              }
            }}
          />
        </div>
      )}
    </FieldShell>
  );
}

export { MoneyInput };
