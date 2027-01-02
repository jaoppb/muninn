// The pages and the entry dialog, each fetched on first use (ADR 0019). Nothing else may import
// them but as types: the build refuses a page in the entry script.
import { createContext } from "preact";
import { useContext } from "preact/hooks";
import { type Chunk, chunk } from "../modules/chunk.ts";

const importers = {
  month: () => import("./month/month-page.tsx").then((module) => module.MonthPage),
  entries: () => import("./entries/entries-page.tsx").then((module) => module.EntriesPage),
  accounts: () => import("./accounts/accounts-page.tsx").then((module) => module.AccountsPage),
  cards: () => import("./cards/cards-page.tsx").then((module) => module.CardsPage),
  organize: () => import("./organize/organize-page.tsx").then((module) => module.OrganizePage),
  settings: () => import("./settings/settings-page.tsx").then((module) => module.SettingsPage),
  signIn: () => import("./sign-in.tsx").then((module) => module.SignInScreen),
  signUp: () => import("./sign-up.tsx").then((module) => module.SignUpScreen),
  entry: () => import("./entry/entry-dialog.tsx").then((module) => module.EntryDialog),
};

type Importers = typeof importers;

type Chunks = { readonly [Key in keyof Importers]: Chunk<Awaited<ReturnType<Importers[Key]>>> };

interface Modules {
  readonly chunks: Chunks;
  // Starts the app over, when a part of it cannot be fetched.
  readonly reload: () => void;
}

const reloadPage = (): void => globalThis.location.reload();

function createModules(from: Importers = importers, reload: () => void = reloadPage): Modules {
  const chunks: Chunks = {
    month: chunk(from.month),
    entries: chunk(from.entries),
    accounts: chunk(from.accounts),
    cards: chunk(from.cards),
    organize: chunk(from.organize),
    settings: chunk(from.settings),
    signIn: chunk(from.signIn),
    signUp: chunk(from.signUp),
    entry: chunk(from.entry),
  };
  return { chunks, reload };
}

const bundled = createModules();

const ModulesContext = createContext<Modules>(bundled);

const useModules = (): Modules => useContext(ModulesContext);

export {
  bundled,
  createModules,
  type Importers,
  importers,
  type Modules,
  ModulesContext,
  useModules,
};
