// The shape of a message catalog, and the parameters each message takes.
interface PluralMessage {
  readonly one: string;
  // Portuguese uses it for millions; `other` answers when it is absent.
  readonly many?: string;
  readonly other: string;
}

type Message = string | PluralMessage;

type Catalog = Readonly<Record<string, Message>>;

// A translation has exactly the keys of its source, each of the same kind.
type Translation<Source extends Catalog> = {
  readonly [Key in keyof Source]: Source[Key] extends string ? string : PluralMessage;
};

type Placeholders<Text> = Text extends `${string}{${infer Name}}${infer Rest}`
  ? Name | Placeholders<Rest>
  : never;

type ParameterNames<Entry> = Entry extends string
  ? Placeholders<Entry>
  : "count" | Placeholders<Entry[keyof Entry]>;

type Parameters<Entry> = [ParameterNames<Entry>] extends [never]
  ? []
  : [parameters: Readonly<Record<ParameterNames<Entry>, string | number>>];

export type { Catalog, Message, Parameters, PluralMessage, Translation };
