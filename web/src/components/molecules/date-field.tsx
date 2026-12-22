import type { VNode } from "preact";
import { useI18n } from "../../i18n/context.ts";
import { formatTypedDate, parseTypedDate } from "../../i18n/date.ts";
import { IconButton } from "../atoms/icon-button.tsx";
import { Calendar } from "../organisms/calendar.tsx";
import { bare, control } from "../shared/classes.ts";
import { useDisclosure } from "../shared/use-dismiss.ts";
import { useTypedText } from "../shared/use-typed-text.ts";
import type { ControlProps } from "../types.ts";
import { FieldShell } from "./field-shell.tsx";

interface Props {
  label: string;
  // `YYYY-MM-DD`.
  value: string | undefined;
  // `undefined` while the text is not a date; the text stays for the person to fix.
  onChange: (value: string | undefined) => void;
  error?: string | undefined;
  disabled?: boolean;
}

function Input({ described, ...props }: Props & { described: ControlProps }): VNode {
  const { value, onChange, disabled = false } = props;
  const { locale, t } = useI18n();
  const [text, setText] = useTypedText(value, locale, {
    parse: parseTypedDate,
    format: formatTypedDate,
  });
  return (
    <input
      {...described}
      class={`${bare} tabular-nums`}
      inputMode="numeric"
      placeholder={t("date.placeholder")}
      value={text}
      disabled={disabled}
      onInput={(event): void => {
        setText(event.currentTarget.value);
        onChange(parseTypedDate(event.currentTarget.value, locale));
      }}
      onBlur={(): void => {
        const parsed = parseTypedDate(text, locale);
        if (parsed !== undefined) {
          setText(formatTypedDate(parsed, locale));
        }
      }}
    />
  );
}

// Typed in the locale's order, or picked from the calendar.
function DateField(props: Props): VNode {
  const { label, value, onChange, error, disabled = false } = props;
  const { t } = useI18n();
  const popup = useDisclosure();
  return (
    <FieldShell label={label} error={error}>
      {(described): VNode => (
        <div ref={popup.root}>
          <div class={`${control} pr-1`}>
            <Input {...props} described={described} />
            <IconButton
              icon="calendar"
              label={t("date.open_calendar")}
              disabled={disabled}
              aria-expanded={popup.open}
              aria-haspopup="dialog"
              onClick={popup.toggle}
            />
          </div>
          {popup.open ? (
            <dialog
              open={true}
              aria-label={t("date.calendar")}
              class="absolute top-full right-0 z-10 m-0 mt-1 ml-auto bg-transparent p-0"
            >
              <Calendar
                value={value}
                focusOnOpen={true}
                onSelect={(date): void => {
                  onChange(date);
                  popup.close();
                }}
              />
            </dialog>
          ) : null}
        </div>
      )}
    </FieldShell>
  );
}

export { DateField };
