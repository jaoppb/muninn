import type { VNode } from "preact";
import { ItemsPage } from "./items-page.tsx";
import { tags } from "./tags.ts";

function TagsPage({ revision }: { revision: number }): VNode {
  return <ItemsPage collection={tags} revision={revision} />;
}

export { TagsPage };
