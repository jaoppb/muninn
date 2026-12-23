// What the picker lists: Default, the suggested brand, then the groups, the kind's own first.
import {
  type BrandKey,
  type GroupId,
  type IconKey,
  type ItemKind,
  kinds,
  pickable,
} from "./icon-catalogue.ts";
import { folded } from "./use-combobox.ts";

interface Section {
  readonly id: string;
  readonly label: "icon.suggested" | `icon.group.${GroupId}` | undefined;
  // `null` is Default.
  readonly keys: readonly (IconKey | null)[];
}

interface Asked {
  readonly kind: ItemKind;
  readonly suggested: BrandKey | undefined;
  readonly query: string;
  // The name and search words of a key, in the current language.
  readonly words: (key: IconKey) => string;
}

// A suggested brand brings the other brands up with it.
function ordered({ kind, suggested }: Asked) {
  const first = suggested === undefined ? kinds[kind].group : "brands";
  return pickable().sort((one, other) => Number(other.id === first) - Number(one.id === first));
}

function sections(asked: Asked): readonly Section[] {
  const { suggested, query, words } = asked;
  const wanted = folded(query);
  const matching = (keys: readonly IconKey[]): IconKey[] =>
    keys.filter((key) => folded(words(key)).includes(wanted));
  const grouped: Section[] = ordered(asked).map(({ id, keys }) => ({
    id,
    label: `icon.group.${id}`,
    keys: matching(keys.filter((key) => key !== suggested)),
  }));
  const top: Section = {
    id: "suggested",
    label: "icon.suggested",
    keys: suggested === undefined ? [] : matching([suggested]),
  };
  const found = [top, ...grouped].filter(({ keys }) => keys.length > 0);
  return [{ id: "default", label: undefined, keys: [null] }, ...found];
}

export { type Section, sections };
