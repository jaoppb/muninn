// The tags as a managed collection.
import { seenParams } from "../../api/client.ts";
import { organizePaths } from "../../session/destination.ts";
import type { Calls, Collection, Words } from "./collection.ts";
import { everyPage } from "./every-page.ts";

const calls: Calls = {
  list: (api) => everyPage((query) => api.send((http) => http.GET("/tags", { params: { query } }))),
  create: (api, body) => api.send((http) => http.POST("/tags", { body })),
  rename: (api, item, name) =>
    api.send((http) => http.PUT("/tags/{id}/name", { params: seenParams(item), body: { name } })),
  changeIcon: (api, item, icon) =>
    api.send((http) => http.PUT("/tags/{id}/icon", { params: seenParams(item), body: { icon } })),
  changeColor: (api, item, color) =>
    api.send((http) => http.PUT("/tags/{id}/color", { params: seenParams(item), body: { color } })),
  archive: (api, item) =>
    api.send((http) => http.PUT("/tags/{id}/archived", { params: seenParams(item) })),
  unarchive: (api, item) =>
    api.send((http) => http.DELETE("/tags/{id}/archived", { params: seenParams(item) })),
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
