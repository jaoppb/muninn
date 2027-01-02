// Fails the build when a page is bundled back into what the first load fetches (ADR 0019).
import type { Plugin } from "vite";

// The modules fetched on first use (src/screens/modules.ts), under src/screens/.
const deferred = [
  "month/month-page.tsx",
  "entries/entries-page.tsx",
  "accounts/accounts-page.tsx",
  "cards/cards-page.tsx",
  "organize/organize-page.tsx",
  "settings/settings-page.tsx",
  "sign-in.tsx",
  "sign-up.tsx",
  "entry/entry-dialog.tsx",
];

interface Built {
  readonly fileName: string;
  readonly isEntry: boolean;
  // The files of the chunks it imports statically.
  readonly imports: readonly string[];
  readonly moduleIds: readonly string[];
}

// The entry chunks and every chunk they import statically, transitively.
function firstLoad(chunks: readonly Built[]): Set<Built> {
  const named = new Map(chunks.map((chunk) => [chunk.fileName, chunk]));
  const loaded = new Set(chunks.filter((chunk) => chunk.isEntry));
  // A set also visits what is added while it is walked.
  for (const chunk of loaded) {
    for (const name of chunk.imports) {
      const imported = named.get(name);
      if (imported) {
        loaded.add(imported);
      }
    }
  }
  return loaded;
}

const holds = (chunk: Built, page: string): boolean =>
  chunk.moduleIds.some((id) => id.endsWith(`/src/screens/${page}`));

// A page that no chunk holds was moved or renamed: the list above must follow it.
function problemsOf(chunks: readonly Built[]): string[] {
  const first = [...firstLoad(chunks)];
  return deferred.flatMap((page) => {
    if (first.some((chunk) => holds(chunk, page))) {
      return [`${page} is in the first load: import it only through src/screens/modules.ts`];
    }
    return chunks.some((chunk) => holds(chunk, page))
      ? []
      : [`${page} is in no chunk: update the list in scripts/split/plugin.ts`];
  });
}

function splitCheck(): Plugin {
  return {
    name: "muninn-split-check",
    apply: "build",
    generateBundle(_, bundle): void {
      const chunks = Object.values(bundle).filter((file) => file.type === "chunk");
      const problems = problemsOf(chunks);
      if (problems.length > 0) {
        this.error(problems.join("\n"));
      }
    },
  };
}

export { type Built, deferred, problemsOf, splitCheck };
