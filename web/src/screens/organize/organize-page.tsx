// The Organize section: one tab for each collection, with the address saying which.
import type { VNode } from "preact";
import { useLocation } from "preact-iso";
import { ItemsPage } from "./items-page.tsx";
import { places } from "./places.ts";
import { sources } from "./sources.ts";
import { tags } from "./tags.ts";

const collections = [tags, places, sources] as const;

function OrganizePage({ revision }: { revision: number }): VNode {
  const { path } = useLocation();
  const shown = collections.find(({ href }) => href === path) ?? tags;
  // Each tab starts afresh: nothing of one list or its dialog is left on another.
  return (
    <ItemsPage key={shown.href} collection={shown} siblings={collections} revision={revision} />
  );
}

export { OrganizePage };
