// What a management screen needs to know about the kind of item it lists.
import type { Api, Outcome, Schemas } from "../../api/client.ts";
import type { ColorKey } from "../../components/shared/color-catalogue.ts";
import type { IconKey, ItemKind } from "../../components/shared/icon-catalogue.ts";
import type { MessageKey } from "../../i18n/catalogs/all.ts";
import type { Done } from "../use-toasts.ts";

// Tags, places and sources are answered alike.
type Item = Schemas["TagResource"];

interface NewItem {
  readonly id: string;
  readonly name: string;
  readonly icon: IconKey | null;
  readonly color: ColorKey | null;
}

// A message without parameters, of a collection's own.
type Word = Extract<
  MessageKey,
  `tag.${string}` | `place.${string}` | `source.${string}` | `organize.${string}`
>;

// The calls of one collection (ADR 0011).
interface Calls {
  readonly list: (api: Api) => Promise<Outcome<Item[]>>;
  readonly create: (api: Api, item: NewItem) => Promise<Outcome<Item>>;
  readonly rename: (api: Api, item: Item, name: string) => Promise<Outcome<Item>>;
  readonly changeIcon: (api: Api, item: Item, icon: IconKey | null) => Promise<Outcome<Item>>;
  readonly changeColor: (api: Api, item: Item, color: ColorKey | null) => Promise<Outcome<Item>>;
  readonly archive: (api: Api, item: Item) => Promise<Outcome<Item>>;
  readonly unarchive: (api: Api, item: Item) => Promise<Outcome<Item>>;
}

interface Words {
  readonly listed: Word;
  readonly archivedHeading: Word;
  readonly newTitle: Word;
  readonly renameTitle: Word;
  readonly emptyTitle: Word;
  readonly emptyBody: Word;
  readonly errorTitle: Word;
  readonly errorBody: Word;
  readonly changed: Word;
  readonly created: Done;
  readonly renamed: Done;
  readonly iconChanged: Done;
  readonly archived: Done;
  readonly unarchived: Done;
}

interface Collection {
  readonly kind: ItemKind;
  readonly href: string;
  readonly calls: Calls;
  readonly words: Words;
}

// What a row asks for.
interface Choices {
  readonly onCreate: () => void;
  readonly onRename: (item: Item) => void;
  readonly onChangeIcon: (item: Item) => void;
  readonly onToggle: (item: Item) => void;
}

export type { Calls, Choices, Collection, Item, NewItem, Word, Words };
