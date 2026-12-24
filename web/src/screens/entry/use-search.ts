// The server search behind a picker: what to offer for the typed text.
import { useEffect, useState } from "preact/hooks";
import type { Api, Failure } from "../../api/client.ts";
import { useApi } from "../../api/context.ts";
import { folded, type Named, type Search } from "../../components/shared/use-combobox.ts";
import { useI18n } from "../../i18n/context.ts";
import { type Catalog, type Item, newestShown, searchItems } from "../items/requests.ts";
import { failureMessage } from "../messages.ts";

// How long typing rests before the text is sent.
const rest = 200;

interface Answer {
  readonly search: string;
  readonly attempt: number;
  readonly items: readonly Item[];
  readonly failure?: Failure | undefined;
}

const activeNamed = (api: Api, catalog: Catalog, search: string) =>
  searchItems(api, catalog, { archived: false, search });

// The answer for `search`, asked once typing rests and again on `retry`.
function useAnswer(catalog: Catalog, search: string) {
  const api = useApi();
  const [answer, setAnswer] = useState<Answer>();
  const [attempt, setAttempt] = useState(0);
  useEffect(() => {
    let current = true;
    const ask = async (): Promise<void> => {
      const found = await activeNamed(api, catalog, search);
      if (current) {
        const items = found.ok ? found.data : [];
        setAnswer({ search, attempt, items, failure: found.ok ? undefined : found.failure });
      }
    };
    const timer = search === "" ? undefined : setTimeout(ask, rest);
    return (): void => {
      current = false;
      clearTimeout(timer);
    };
  }, [api, catalog, search, attempt]);
  const retry = (): void => setAttempt((before) => before + 1);
  const current = answer?.search === search && answer.attempt === attempt;
  return { answer: current ? answer : undefined, retry };
}

// With nothing typed, the newest active ones; an amended entry's archived ones are always offered.
function offered(known: readonly Item[], answer: Answer | undefined, typed: string): Item[] {
  const wanted = folded(typed);
  const active = known.filter((item) => item.archivedAt === null);
  const found = wanted === "" ? active.slice(0, newestShown) : (answer?.items ?? active);
  const kept = known.filter(
    (item) => item.archivedAt !== null && folded(item.name).includes(wanted),
  );
  return [...found, ...kept];
}

interface Settings {
  catalog: Catalog;
  // The items the form holds, newest first.
  known: readonly Item[];
  // Waits for a lookup before the entry is saved.
  track: <Found>(lookup: Promise<Found>) => Promise<Found>;
  // An item of an answer is now part of what the form holds.
  keep: (item: Item) => void;
}

function useSearch({ catalog, known, track, keep }: Settings) {
  const api = useApi();
  const { t } = useI18n();
  const [typed, setTyped] = useState("");
  const search = typed.trim();
  const { answer, retry } = useAnswer(catalog, search);
  const failure = answer?.failure;
  const options = offered(known, answer, search);
  const find = async (name: string): Promise<Named | undefined> => {
    const found = await track(activeNamed(api, catalog, name.trim()));
    const items = found.ok ? found.data : [];
    const same = items.find((item) => folded(item.name) === folded(name));
    if (same !== undefined) {
      keep(same);
    }
    return same;
  };
  const state: Search = {
    onQuery: setTyped,
    settled: search === "" || (answer !== undefined && failure === undefined),
    failure: failure === undefined ? undefined : failureMessage(failure, t),
    retry,
    find,
  };
  // The one picked may come from an answer, which the form does not hold.
  const picked = (id: string): void => {
    const item = [...(answer?.items ?? []), ...known].find((other) => other.id === id);
    if (item !== undefined) {
      keep(item);
    }
  };
  return { options, search: state, picked };
}

export { useSearch };
