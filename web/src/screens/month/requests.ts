// The call of the month view (ADR 0011).
import type { Api, Outcome, Schemas } from "../../api/client.ts";

type Month = Schemas["MonthResource"];
type Currency = Schemas["MonthCurrency"];

function readMonth(api: Api, month: string): Promise<Outcome<Month>> {
  return api.send((http) => http.GET("/months/{month}", { params: { path: { month } } }));
}

export { type Currency, type Month, readMonth };
