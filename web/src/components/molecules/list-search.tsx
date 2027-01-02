// The search field on top of a long list. It stays in place while the list scrolls under it.
import type { InputHTMLAttributes, VNode } from "preact";
import { useEffect, useRef } from "preact/hooks";
import { useI18n } from "../../i18n/context.ts";
import { bare, control } from "../shared/classes.ts";

interface Props {
  value: string;
  onSearch: (value: string) => void;
  // From 768px up only: on a phone the keyboard would cover the list.
  focused: boolean;
  // What ties the field to its list.
  input?: InputHTMLAttributes<HTMLInputElement>;
}

function ListSearch({ value, onSearch, focused, input }: Props): VNode {
  const { t } = useI18n();
  const field = useRef<HTMLInputElement>(null);
  // After the popup is shown: a hidden field takes no focus.
  useEffect(() => {
    if (focused) {
      field.current?.focus({ preventScroll: true });
    }
  }, [focused]);
  return (
    <div class={`${control} min-h-11`}>
      <input
        {...({
          ...input,
          type: "text",
          enterKeyHint: "search",
          autoComplete: "off",
          "aria-label": t("list.search"),
          placeholder: t("list.search"),
          class: bare,
          value,
        } as InputHTMLAttributes)}
        ref={field}
        onInput={(event): void => onSearch(event.currentTarget.value)}
      />
    </div>
  );
}

// Under the search when nothing matches. It is always there, so a screen reader hears it change.
function NoResults({ shown }: { shown: boolean }): VNode {
  const { t } = useI18n();
  return (
    <div role="status" class="text-center text-body text-text-secondary">
      {shown ? <p class="p-2">{t("list.empty")}</p> : null}
    </div>
  );
}

export { ListSearch, NoResults };
