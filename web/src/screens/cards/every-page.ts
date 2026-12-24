// A whole list of the API, page after page.
import type { Outcome } from "../../api/client.ts";

interface Page<One> {
  items: One[];
  next: string | null;
}

async function everyPage<One>(
  read: (cursor?: string) => Promise<Outcome<Page<One>>>,
  cursor?: string,
): Promise<Outcome<One[]>> {
  const page = await read(cursor);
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
