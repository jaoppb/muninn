// Long lists carry a search field inside them.
import type { Option } from "../types.ts";
import { folded } from "./use-combobox.ts";

const longest = 10;

const isLong = (options: readonly Option[]): boolean => options.length > longest;

const textOf = ({ code, label }: Option): string =>
  folded(code === undefined ? label : `${code} ${label}`);

// Any part of the code or of the label, ignoring case and accents.
function matching<Found extends Option>(options: readonly Found[], query: string): Found[] {
  const wanted = folded(query);
  return options.filter((option) => textOf(option).includes(wanted));
}

export { isLong, matching, textOf };
