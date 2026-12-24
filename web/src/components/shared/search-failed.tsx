// The popup of a picker whose search failed: why, and one option to ask again.
import type { VNode } from "preact";
import { useI18n } from "../../i18n/context.ts";
import { popup } from "./classes.ts";
import type { Combobox, Search } from "./use-combobox.ts";

interface Props {
  combobox: Combobox;
  search: Search;
  label: string;
}

function SearchFailed({ combobox, search, label }: Props): VNode | null {
  const { t } = useI18n();
  const { open, failed, listId } = combobox;
  if (!(open && failed)) {
    return null;
  }
  return (
    <div class={`${popup} top-full right-0 left-0 mt-1 border-border-default`}>
      <p role="alert" class="p-2 text-body text-danger-solid">
        {search.failure}
      </p>
      <div id={listId} role="listbox" aria-label={label} tabIndex={-1}>
        <button
          type="button"
          id={`${listId}-retry`}
          role="option"
          tabIndex={-1}
          aria-selected={true}
          class="flex w-full cursor-pointer rounded-sm bg-accent-subtle p-2 text-left text-accent-text text-body outline-2 -outline-offset-2 outline-accent-graphic"
          // Keeps the focus in the input, so the list stays open.
          onMouseDown={(event): void => event.preventDefault()}
          onClick={search.retry}
        >
          {t("common.retry")}
        </button>
      </div>
    </div>
  );
}

export { SearchFailed };
