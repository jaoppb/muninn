// The calls of tags, places and sources, which are answered alike (ADR 0011).
import type { Api, Outcome, Schemas } from "../../api/client.ts";
import type { ColorKey } from "../../components/shared/color-catalogue.ts";
import type { IconKey } from "../../components/shared/icon-catalogue.ts";
import { everyPage } from "../organize/every-page.ts";

type Catalog = "places" | "sources" | "tags";

type Item = Schemas["TagResource"];

interface NewItem {
  readonly id: string;
  readonly name: string;
  readonly icon: IconKey | null;
  readonly color: ColorKey | null;
}

// What a picker shows before anything is typed.
const newestShown = 20;

async function newestItems(api: Api, catalog: Catalog): Promise<Outcome<Item[]>> {
  const query = { archived: false, limit: newestShown };
  const page = await api.send<{ items: Item[] }>((http) =>
    http.GET(`/${catalog}`, { params: { query } }),
  );
  return page.ok ? { ok: true, data: page.data.items } : page;
}

interface Asked {
  readonly archived: boolean;
  readonly search: string;
}

// Every item whose name contains the text, so none is out of reach behind a page.
function searchItems(api: Api, catalog: Catalog, asked: Asked): Promise<Outcome<Item[]>> {
  return everyPage((page) =>
    api.send((http) => http.GET(`/${catalog}`, { params: { query: { ...asked, ...page } } })),
  );
}

function readItem(api: Api, catalog: Catalog, id: string): Promise<Outcome<Item>> {
  return api.send((http) => http.GET(`/${catalog}/{id}`, { params: { path: { id } } }));
}

function createItem(api: Api, catalog: Catalog, body: NewItem): Promise<Outcome<Item>> {
  return api.send((http) => http.POST(`/${catalog}`, { body }));
}

function unarchiveItem(api: Api, catalog: Catalog, item: Item): Promise<Outcome<Item>> {
  const { id, version } = item;
  return api.send((http) =>
    http.POST(`/${catalog}/{id}/unarchive`, { params: { path: { id } }, body: { version } }),
  );
}

function changeItemIcon(
  api: Api,
  catalog: Catalog,
  item: Item,
  icon: IconKey | null,
): Promise<Outcome<Item>> {
  const { id, version } = item;
  return api.send((http) =>
    http.POST(`/${catalog}/{id}/change-icon`, {
      params: { path: { id } },
      body: { icon, version },
    }),
  );
}

function changeItemColor(
  api: Api,
  catalog: Catalog,
  item: Item,
  color: ColorKey | null,
): Promise<Outcome<Item>> {
  const { id, version } = item;
  return api.send((http) =>
    http.POST(`/${catalog}/{id}/change-color`, {
      params: { path: { id } },
      body: { color, version },
    }),
  );
}

export {
  type Catalog,
  changeItemColor,
  changeItemIcon,
  createItem,
  type Item,
  type NewItem,
  newestItems,
  newestShown,
  readItem,
  searchItems,
  unarchiveItem,
};
