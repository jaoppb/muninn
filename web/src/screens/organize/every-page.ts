// A collection is shown whole, so each page asks for the next.
import type { Outcome } from "../../api/client.ts";
import type { Item } from "./collection.ts";

const pageSize = 100;

interface Query {
  limit: number;
  cursor?: string;
}

interface Page {
  items: Item[];
  next: string | null;
}

async function everyPage(
  read: (query: Query) => Promise<Outcome<Page>>,
  cursor?: string,
): Promise<Outcome<Item[]>> {
  const page = await read({ limit: pageSize, ...(cursor === undefined ? {} : { cursor }) });
  if (!page.ok) {
    return page;
  }
  const { items, next } = page.data;
  if (next === null) {
    return { ok: true, data: items };
  }
  const rest = await everyPage(read, next);
  return rest.ok ? { ok: true, data: [...items, ...rest.data] } : rest;
}

export { everyPage };
