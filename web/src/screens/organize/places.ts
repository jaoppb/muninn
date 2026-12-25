// The places as a managed collection.
import { seenParams } from "../../api/client.ts";
import { organizePaths } from "../../session/destination.ts";
import type { Calls, Collection, Words } from "./collection.ts";
import { everyPage } from "./every-page.ts";

const calls: Calls = {
  list: (api) =>
    everyPage((query) => api.send((http) => http.GET("/places", { params: { query } }))),
  create: (api, body) => api.send((http) => http.POST("/places", { body })),
  rename: (api, item, name) =>
    api.send((http) => http.PUT("/places/{id}/name", { params: seenParams(item), body: { name } })),
  changeIcon: (api, item, icon) =>
    api.send((http) => http.PUT("/places/{id}/icon", { params: seenParams(item), body: { icon } })),
  changeColor: (api, item, color) =>
    api.send((http) =>
      http.PUT("/places/{id}/color", { params: seenParams(item), body: { color } }),
    ),
  archive: (api, item) =>
    api.send((http) => http.PUT("/places/{id}/archived", { params: seenParams(item) })),
  unarchive: (api, item) =>
    api.send((http) => http.DELETE("/places/{id}/archived", { params: seenParams(item) })),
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
