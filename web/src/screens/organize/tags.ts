// The tags as a managed collection.
import type { Api, Outcome } from "../../api/client.ts";
import { sectionPaths } from "../../session/destination.ts";
import type { Calls, Collection, Item, Words } from "./collection.ts";

const pageSize = 100;

// Every tag: the list is shown whole, so each page asks for the next.
async function listTags(api: Api, cursor?: string): Promise<Outcome<Item[]>> {
  const query = { limit: pageSize, ...(cursor === undefined ? {} : { cursor }) };
  const page = await api.send((http) => http.GET("/tags", { params: { query } }));
  if (!page.ok) {
    return page;
  }
  const { items, next } = page.data;
  if (next === null) {
    return { ok: true, data: items };
  }
  const rest = await listTags(api, next);
  return rest.ok ? { ok: true, data: [...items, ...rest.data] } : rest;
}

const calls: Calls = {
  list: (api) => listTags(api),
  create: (api, body) => api.send((http) => http.POST("/tags", { body })),
  rename: (api, { id, version }, name) =>
    api.send((http) =>
      http.POST("/tags/{id}/rename", { params: { path: { id } }, body: { name, version } }),
    ),
  changeIcon: (api, { id, version }, icon) =>
    api.send((http) =>
      http.POST("/tags/{id}/change-icon", { params: { path: { id } }, body: { icon, version } }),
    ),
  archive: (api, { id, version }) =>
    api.send((http) =>
      http.POST("/tags/{id}/archive", { params: { path: { id } }, body: { version } }),
    ),
  unarchive: (api, { id, version }) =>
    api.send((http) =>
      http.POST("/tags/{id}/unarchive", { params: { path: { id } }, body: { version } }),
    ),
};

const words: Words = {
  listed: "organize.tags",
  archivedHeading: "tag.archived_heading",
  newTitle: "tag.new",
  renameTitle: "tag.rename_title",
  emptyTitle: "tag.empty_title",
  emptyBody: "tag.empty_body",
  errorTitle: "tag.error_title",
  errorBody: "tag.error_body",
  changed: "tag.changed_elsewhere",
  created: "tag.created_toast",
  renamed: "tag.renamed_toast",
  iconChanged: "tag.icon_toast",
  archived: "tag.archived_toast",
  unarchived: "tag.unarchived_toast",
};

const tags: Collection = { kind: "tag", href: sectionPaths.organize, calls, words };

export { tags };
