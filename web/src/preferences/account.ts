// The signed-in person's language and theme: what the account chose is copied to this device, what
// only the device chose fills what the account never did, and a switch is saved to the account.
import { type Api, type Failure, ifMatch, type Outcome, type Schemas } from "../api/client.ts";
import { type Chosen, choosing, type Name, names, type PreferencesStore } from "./store.ts";

type Kept = Schemas["PreferencesResource"];
type Saved = Schemas["LocalePreferenceResource"] | Schemas["ThemePreferenceResource"];

const preconditionFailed = 412;

interface Account {
  // The preferences a session answered with, of the user `owner`.
  adopt: (owner: string, kept: Kept) => void;
  // Nobody is signed in.
  end: () => void;
  // The state the server says the preferences are in: reads them when it is not the one held.
  seen: (revision: string) => void;
  // Applies at once on this device and saves to the account; the failure when it could not.
  choose: (chosen: Chosen) => Promise<Failure | undefined>;
}

interface State {
  readonly api: Api;
  readonly store: PreferencesStore;
  owner: string | undefined;
  kept: Kept | undefined;
  // The choices on their way to the server, which nothing read meanwhile may replace.
  readonly saving: Name[];
  queue: Promise<unknown>;
  reading: boolean;
}

const revisionOf = ({ locale, theme, timeZone }: Kept): string =>
  `${locale.version}.${theme.version}.${timeZone.version}`;

function put(api: Api, chosen: Chosen, version: number): Promise<Outcome<Saved>> {
  const params = { header: ifMatch(version) };
  return chosen.name === "locale"
    ? api.send<Saved>((http) =>
        http.PUT("/preferences/locale", { params, body: { chosen: chosen.value } }),
      )
    : api.send<Saved>((http) =>
        http.PUT("/preferences/theme", { params, body: { chosen: chosen.value } }),
      );
}

// Saves one after the other, so the last switch is the one the account ends with.
function queued<Result>(state: State, name: Name, task: () => Promise<Result>): Promise<Result> {
  state.saving.push(name);
  const done = state.queue.then(task).finally(() => {
    state.saving.splice(state.saving.indexOf(name), 1);
  });
  state.queue = done.catch((error: unknown) => console.error(error));
  return done;
}

async function save(state: State, chosen: Chosen): Promise<Outcome<Saved> | undefined> {
  const { kept, owner } = state;
  if (kept === undefined) {
    return undefined;
  }
  const outcome = await put(state.api, chosen, kept[chosen.name].version);
  if (outcome.ok && state.owner === owner && state.kept !== undefined) {
    state.kept = { ...state.kept, [chosen.name]: outcome.data };
  }
  return outcome;
}

// A choice made on this device that the account never made becomes the account's.
function fill(state: State, chosen: Chosen): void {
  queued(state, chosen.name, async () => {
    const outcome = await save(state, chosen);
    const device = state.store.load();
    if (outcome?.ok === true && device[chosen.name] === chosen.value) {
      state.store.save(choosing(device, chosen, true));
    }
  });
}

function onDevice(state: State, name: Name): Chosen | undefined {
  const { locale, theme, owned = [] } = state.store.load();
  if (owned.includes(name)) {
    return undefined;
  }
  if (name === "locale") {
    return locale === undefined ? undefined : { name, value: locale };
  }
  return theme === undefined ? undefined : { name, value: theme };
}

const accountsChoice = (name: Name, kept: Kept): Chosen =>
  name === "locale"
    ? { name, value: kept.locale.effective }
    : { name, value: kept.theme.effective };

// Takes what the server says, one preference at a time: only a newer version replaces a held one.
function learnOne(state: State, name: Name, next: Kept): void {
  const before = state.kept?.[name];
  if (before !== undefined && before.version >= next[name].version) {
    return;
  }
  const own = before === undefined && next[name].chosen === null;
  const chosen = own ? onDevice(state, name) : undefined;
  if (chosen !== undefined) {
    fill(state, chosen);
  } else if (!state.saving.includes(name)) {
    state.store.save(choosing(state.store.load(), accountsChoice(name, next), true));
  }
}

function learn(state: State, next: Kept): void {
  for (const name of names) {
    learnOne(state, name, next);
  }
  const held = state.kept ?? next;
  state.kept = {
    locale: held.locale.version > next.locale.version ? held.locale : next.locale,
    theme: held.theme.version > next.theme.version ? held.theme : next.theme,
    timeZone: next.timeZone,
  };
}

async function reread(state: State): Promise<void> {
  const { owner } = state;
  const outcome = await state.api.send((http) => http.GET("/preferences"));
  if (outcome.ok && state.owner === owner) {
    learn(state, outcome.data);
  }
}

async function choose(state: State, chosen: Chosen): Promise<Failure | undefined> {
  let outcome = await save(state, chosen);
  // Changed elsewhere since it was read: take the new version and repeat once.
  const failure = outcome?.ok === false ? outcome.failure : undefined;
  if (failure?.kind === "api" && failure.status === preconditionFailed) {
    await reread(state);
    outcome = await save(state, chosen);
  }
  return outcome?.ok === false ? outcome.failure : undefined;
}

function createAccount(api: Api, store: PreferencesStore): Account {
  const state: State = {
    api,
    store,
    owner: undefined,
    kept: undefined,
    saving: [],
    queue: Promise.resolve(),
    reading: false,
  };
  return {
    adopt(owner, kept): void {
      if (state.owner !== owner) {
        state.owner = owner;
        state.kept = undefined;
      }
      learn(state, kept);
    },
    end(): void {
      state.owner = undefined;
      state.kept = undefined;
    },
    seen(revision): void {
      if (state.kept === undefined || state.reading || revision === revisionOf(state.kept)) {
        return;
      }
      state.reading = true;
      reread(state).finally(() => {
        state.reading = false;
      });
    },
    choose(chosen): Promise<Failure | undefined> {
      store.save(choosing(store.load(), chosen, true));
      return queued(state, chosen.name, () => choose(state, chosen));
    },
  };
}

export { type Account, createAccount };
