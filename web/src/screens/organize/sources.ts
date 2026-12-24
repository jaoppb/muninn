// The sources as a managed collection.
import { organizePaths } from "../../session/destination.ts";
import type { Calls, Collection, Words } from "./collection.ts";
import { everyPage } from "./every-page.ts";

const calls: Calls = {
  list: (api) =>
    everyPage((query) => api.send((http) => http.GET("/sources", { params: { query } }))),
  create: (api, body) => api.send((http) => http.POST("/sources", { body })),
  rename: (api, { id, version }, name) =>
    api.send((http) =>
      http.POST("/sources/{id}/rename", { params: { path: { id } }, body: { name, version } }),
    ),
  changeIcon: (api, { id, version }, icon) =>
    api.send((http) =>
      http.POST("/sources/{id}/change-icon", { params: { path: { id } }, body: { icon, version } }),
    ),
  changeColor: (api, { id, version }, color) =>
    api.send((http) =>
      http.POST("/sources/{id}/change-color", {
        params: { path: { id } },
        body: { color, version },
      }),
    ),
  archive: (api, { id, version }) =>
    api.send((http) =>
      http.POST("/sources/{id}/archive", { params: { path: { id } }, body: { version } }),
    ),
  unarchive: (api, { id, version }) =>
    api.send((http) =>
      http.POST("/sources/{id}/unarchive", { params: { path: { id } }, body: { version } }),
    ),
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
