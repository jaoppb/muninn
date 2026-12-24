// The places as a managed collection.
import { organizePaths } from "../../session/destination.ts";
import type { Calls, Collection, Words } from "./collection.ts";
import { everyPage } from "./every-page.ts";

const calls: Calls = {
  list: (api) =>
    everyPage((query) => api.send((http) => http.GET("/places", { params: { query } }))),
  create: (api, body) => api.send((http) => http.POST("/places", { body })),
  rename: (api, { id, version }, name) =>
    api.send((http) =>
      http.POST("/places/{id}/rename", { params: { path: { id } }, body: { name, version } }),
    ),
  changeIcon: (api, { id, version }, icon) =>
    api.send((http) =>
      http.POST("/places/{id}/change-icon", { params: { path: { id } }, body: { icon, version } }),
    ),
  changeColor: (api, { id, version }, color) =>
    api.send((http) =>
      http.POST("/places/{id}/change-color", {
        params: { path: { id } },
        body: { color, version },
      }),
    ),
  archive: (api, { id, version }) =>
    api.send((http) =>
      http.POST("/places/{id}/archive", { params: { path: { id } }, body: { version } }),
    ),
  unarchive: (api, { id, version }) =>
    api.send((http) =>
      http.POST("/places/{id}/unarchive", { params: { path: { id } }, body: { version } }),
    ),
};

const words: Words = {
  listed: "organize.places",
  archivedHeading: "place.archived_heading",
  newTitle: "place.new",
  renameTitle: "place.rename_title",
  emptyTitle: "place.empty_title",
  emptyBody: "place.empty_body",
  errorTitle: "place.error_title",
  errorBody: "place.error_body",
  changed: "place.changed_elsewhere",
  created: "place.created_toast",
  renamed: "place.renamed_toast",
  iconChanged: "place.icon_toast",
  archived: "place.archived_toast",
  unarchived: "place.unarchived_toast",
};

const places: Collection = { kind: "place", href: organizePaths.places, calls, words };

export { places };
