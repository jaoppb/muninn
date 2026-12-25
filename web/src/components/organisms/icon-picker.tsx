// The Figma `Icon picker`: a search field and the color swatches over the grid of icons.
import type { VNode } from "preact";
import { useState } from "preact/hooks";
import { useI18n } from "../../i18n/context.ts";
import { bare, frame } from "../shared/classes.ts";
import type { ColorKey } from "../shared/color-catalogue.ts";
import type { BrandKey, IconKey, ItemKind } from "../shared/icon-catalogue.ts";
import { sections } from "../shared/icon-sections.ts";
import { ColorSwatches } from "./color-swatches.tsx";
import { IconGrid } from "./icon-grid.tsx";

// 6px, so it clears the check badge in the popover's 12px margin. Firefox takes only `thin`.
const scrollbar =
  "[&::-webkit-scrollbar]:w-1.5 [&::-webkit-scrollbar-thumb]:rounded-full [&::-webkit-scrollbar-thumb]:bg-border-control supports-[-moz-appearance:none]:[scrollbar-width:thin]";

interface Props {
  kind: ItemKind;
  value: IconKey | null;
  suggested: BrandKey | undefined;
  onPick: (value: IconKey | null) => void;
  color: ColorKey | null;
  onColor: (color: ColorKey | null) => void;
}

function IconPicker({ kind, value, suggested, onPick, color, onColor }: Props): VNode {
  const { t } = useI18n();
  const [query, setQuery] = useState("");
  const words = (key: IconKey): string => `${t(`icon.${key}`)} ${t(`icon.${key}.words`)}`;
  const shown = sections({ kind, suggested, query, words });
  return (
    <div class="@container flex min-h-0 flex-1 flex-col gap-3">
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
      <ColorSwatches value={color} onPick={onColor} />
      {/* The inset keeps the check badge and the focus ring of the outer options unclipped. The
          list reaches into the right margin, where a scrollbar sits without narrowing the icons. */}
      <div class={`-my-2 -mr-3 -ml-2 min-h-0 flex-1 overflow-y-auto py-2 pl-2 ${scrollbar}`}>
        <div class="flex w-[100cqw] flex-col gap-3">
          <IconGrid kind={kind} sections={shown} value={value} onPick={onPick} />
          <p role="status" class="text-body text-text-secondary">
            {shown.length === 1 && query !== "" ? t("icon.none") : ""}
          </p>
        </div>
      </div>
    </div>
  );
}

export { IconPicker };
