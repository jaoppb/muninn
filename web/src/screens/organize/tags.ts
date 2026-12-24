// The tags as a managed collection.
import { organizePaths } from "../../session/destination.ts";
import type { Calls, Collection, Words } from "./collection.ts";
import { everyPage } from "./every-page.ts";

const calls: Calls = {
  list: (api) => everyPage((query) => api.send((http) => http.GET("/tags", { params: { query } }))),
  create: (api, body) => api.send((http) => http.POST("/tags", { body })),
  rename: (api, { id, version }, name) =>
    api.send((http) =>
      http.POST("/tags/{id}/rename", { params: { path: { id } }, body: { name, version } }),
    ),
  changeIcon: (api, { id, version }, icon) =>
    api.send((http) =>
      http.POST("/tags/{id}/change-icon", { params: { path: { id } }, body: { icon, version } }),
    ),
  changeColor: (api, { id, version }, color) =>
    api.send((http) =>
      http.POST("/tags/{id}/change-color", { params: { path: { id } }, body: { color, version } }),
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

const tags: Collection = { kind: "tag", href: organizePaths.tags, calls, words };

export { tags };
