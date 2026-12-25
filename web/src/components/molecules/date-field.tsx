import type { VNode } from "preact";
import { useI18n } from "../../i18n/context.ts";
import { formatTypedDate, parseTypedDate } from "../../i18n/date.ts";
import { IconButton } from "../atoms/icon-button.tsx";
import { Calendar } from "../organisms/calendar.tsx";
import { Popup } from "../organisms/popup.tsx";
import { bare, control, floating } from "../shared/classes.ts";
import { useDisclosure } from "../shared/use-dismiss.ts";
import { useNarrow } from "../shared/use-narrow.ts";
import { useTypedText } from "../shared/use-typed-text.ts";
import type { ControlProps } from "../types.ts";
import { FieldShell } from "./field-shell.tsx";

interface Props {
  label: string;
  // `YYYY-MM-DD`.
  value: string | undefined;
  // `undefined` while the text is not a date; the text stays for the person to fix.
  onChange: (value: string | undefined) => void;
  // What was typed or picked, to tell an empty field from a wrong one.
  onText?: (text: string) => void;
  error?: string | undefined;
  // Under the field while nothing is wrong with it.
  help?: string | undefined;
  disabled?: boolean;
  // The edge of the field the calendar lines up with: `start` in a column at the left of a dialog.
  align?: "start" | "end";
}

function Input({ described, ...props }: Props & { described: ControlProps }): VNode {
  const { value, onChange, onText, disabled = false } = props;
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
        onText?.(event.currentTarget.value);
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

// The calendar draws its own box.
const calendarBox = `${floating} border-0 bg-transparent p-0`;

// Typed in the locale's order, or picked from the calendar.
function DateField(props: Props): VNode {
  const { label, value, onChange, onText, error, help, disabled = false, align = "end" } = props;
  const { t } = useI18n();
  const popup = useDisclosure();
  const narrow = useNarrow();
  return (
    <FieldShell label={label} error={error} help={help}>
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
            <Popup
              title={narrow ? label : t("date.calendar")}
              onClose={popup.close}
              box={{ class: calendarBox, align, fit: "move", dialog: true }}
            >
              <Calendar
                value={value}
                focusOnOpen={true}
                onSelect={(date): void => {
                  onText?.(date);
                  onChange(date);
                  popup.close();
                }}
              />
            </Popup>
          ) : null}
        </div>
      )}
    </FieldShell>
  );
}

export { DateField };
