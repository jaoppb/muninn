import type { VNode } from "preact";
import { useEffect, useRef } from "preact/hooks";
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
  // What was typed or picked, to tell an empty field from a wrong one.
  onText?: (text: string) => void;
  error?: string | undefined;
  // Under the field while nothing is wrong with it.
  help?: string | undefined;
  disabled?: boolean;
  // The edge of the field the calendar lines up with: `start` in a column at the left of a dialog,
  // which would cut off a calendar reaching past it.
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

// A dialog scrolls, and would leave the lower weeks of the calendar out of sight.
function useShown(open: boolean) {
  const shown = useRef<HTMLDialogElement>(null);
  useEffect(() => {
    if (open) {
      shown.current?.scrollIntoView?.({ block: "nearest" });
    }
  }, [open]);
  return shown;
}

// Typed in the locale's order, or picked from the calendar.
function DateField(props: Props): VNode {
  const { label, value, onChange, onText, error, help, disabled = false, align = "end" } = props;
  const { t } = useI18n();
  const popup = useDisclosure();
  const shown = useShown(popup.open);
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
            <dialog
              ref={shown}
              open={true}
              aria-label={t("date.calendar")}
              class={`absolute top-full z-10 m-0 mt-1 bg-transparent p-0 ${align === "start" ? "right-auto left-0" : "right-0 ml-auto"}`}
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
            </dialog>
          ) : null}
        </div>
      )}
    </FieldShell>
  );
}

export { DateField };
