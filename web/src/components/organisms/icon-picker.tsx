// The Figma `Icon picker`: a search field over the grid of icons.
import type { VNode } from "preact";
import { useState } from "preact/hooks";
import { useI18n } from "../../i18n/context.ts";
import { bare, frame } from "../shared/classes.ts";
import type { BrandKey, IconKey, ItemKind } from "../shared/icon-catalogue.ts";
import { sections } from "../shared/icon-sections.ts";
import { IconGrid } from "./icon-grid.tsx";

interface Props {
  kind: ItemKind;
  value: IconKey | null;
  suggested: BrandKey | undefined;
  onPick: (value: IconKey | null) => void;
}

function IconPicker({ kind, value, suggested, onPick }: Props): VNode {
  const { t } = useI18n();
  const [query, setQuery] = useState("");
  const words = (key: IconKey): string => `${t(`icon.${key}`)} ${t(`icon.${key}.words`)}`;
  const shown = sections({ kind, suggested, query, words });
  return (
    <div class="flex min-h-0 flex-1 flex-col gap-3">
      <div class={`${frame} shrink-0`}>
        <input
          type="text"
          data-initial-focus="true"
          autocomplete="off"
          class={bare}
          aria-label={t("icon.search")}
          placeholder={t("icon.search")}
          value={query}
          onInput={(event): void => setQuery(event.currentTarget.value)}
          // The picker may sit inside a form, which Enter would otherwise submit.
          onKeyDown={(event): void => {
            if (event.key === "Enter") {
              event.preventDefault();
            }
          }}
        />
      </div>
      {/* The inset keeps the check badge and the focus ring of the outer options unclipped. */}
      <div class="-m-2 flex min-h-0 flex-1 flex-col gap-3 overflow-y-auto p-2">
        <IconGrid kind={kind} sections={shown} value={value} onPick={onPick} />
        <p role="status" class="text-body text-text-secondary">
          {shown.length === 1 && query !== "" ? t("icon.none") : ""}
        </p>
      </div>
    </div>
  );
}

export { IconPicker };
