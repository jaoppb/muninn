import { open, type Routes, signedIn } from "./support.tsx";
import { tag } from "./tags-support.tsx";

const kinds = [
  {
    one: "place",
    many: "Places",
    path: "/organize/places",
    api: "/places",
    portuguese: ["Locais", "Arquivados"],
  },
  {
    one: "source",
    many: "Sources",
    path: "/organize/sources",
    api: "/sources",
    portuguese: ["Fontes", "Arquivadas"],
  },
] as const;

// Places and sources are answered like tags.
const home = tag("h", "Casa");
const works = tag("w", "Reforma", { archivedAt: "2026-03-10T12:30:05.007Z", version: 2 });

type Kind = (typeof kinds)[number];

function visitor({ path }: Kind) {
  return (routes: Routes) => open(path, { ...signedIn(), ...routes });
}

export { home, type Kind, kinds, visitor, works };
