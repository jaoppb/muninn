// The sources as a managed collection.
import { seenParams } from "../../api/client.ts";
import { organizePaths } from "../../session/destination.ts";
import type { Calls, Collection, Words } from "./collection.ts";
import { everyPage } from "./every-page.ts";

const calls: Calls = {
  list: (api) =>
    everyPage((query) => api.send((http) => http.GET("/sources", { params: { query } }))),
  create: (api, body) => api.send((http) => http.POST("/sources", { body })),
  rename: (api, item, name) =>
    api.send((http) =>
      http.PUT("/sources/{id}/name", { params: seenParams(item), body: { name } }),
    ),
  changeIcon: (api, item, icon) =>
    api.send((http) =>
      http.PUT("/sources/{id}/icon", { params: seenParams(item), body: { icon } }),
    ),
  changeColor: (api, item, color) =>
    api.send((http) =>
      http.PUT("/sources/{id}/color", { params: seenParams(item), body: { color } }),
    ),
  archive: (api, item) =>
    api.send((http) => http.PUT("/sources/{id}/archived", { params: seenParams(item) })),
  unarchive: (api, item) =>
    api.send((http) => http.DELETE("/sources/{id}/archived", { params: seenParams(item) })),
};

const words: Words = {
  listed: "organize.sources",
  archivedHeading: "source.archived_heading",
  newTitle: "source.new",
  renameTitle: "source.rename_title",
  emptyTitle: "source.empty_title",
  emptyBody: "source.empty_body",
  errorTitle: "source.error_title",
  errorBody: "source.error_body",
  changed: "source.changed_elsewhere",
  created: "source.created_toast",
  renamed: "source.renamed_toast",
  iconChanged: "source.icon_toast",
  archived: "source.archived_toast",
  unarchived: "source.unarchived_toast",
};

const sources: Collection = { kind: "source", href: organizePaths.sources, calls, words };

export { sources };
