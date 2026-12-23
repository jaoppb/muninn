// The call of the month view (ADR 0011).
import type { Api, Outcome, Schemas } from "../../api/client.ts";

type Month = Schemas["MonthResource"];
type Currency = Schemas["MonthCurrency"];
// The report names its tags without their icons, so they are read beside it.
type TagIcons = ReadonlyMap<string, Schemas["Icon"] | null | undefined>;

function readMonth(api: Api, month: string): Promise<Outcome<Month>> {
  return api.send((http) => http.GET("/months/{month}", { params: { path: { month } } }));
}

export { type Currency, type Month, readMonth, type TagIcons };
