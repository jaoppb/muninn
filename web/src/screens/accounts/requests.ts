// The calls of the bank accounts screen (ADR 0011).
import type { Api, Outcome, Schemas } from "../../api/client.ts";

type Account = Schemas["AccountResource"];
type NewAccount = Schemas["OpenAccountBody"];

const pageSize = 100;

// Every account, newest first: the list is shown whole, so each page asks for the next.
async function listAccounts(api: Api, cursor?: string): Promise<Outcome<Account[]>> {
  const query = { limit: pageSize, ...(cursor === undefined ? {} : { cursor }) };
  const page = await api.send((http) => http.GET("/api/v1/accounts", { params: { query } }));
  if (!page.ok) {
    return page;
  }
  const { items, next } = page.data;
  if (next === null) {
    return { ok: true, data: items };
  }
  const rest = await listAccounts(api, next);
  return rest.ok ? { ok: true, data: [...items, ...rest.data] } : rest;
}

function openAccount(api: Api, body: NewAccount): Promise<Outcome<Account>> {
  return api.send((http) => http.POST("/api/v1/accounts", { body }));
}

function renameAccount(api: Api, account: Account, name: string): Promise<Outcome<Account>> {
  const { id, version } = account;
  return api.send((http) =>
    http.POST("/api/v1/accounts/{id}/rename", {
      params: { path: { id } },
      body: { name, version },
    }),
  );
}

function archiveAccount(api: Api, account: Account): Promise<Outcome<Account>> {
  const { id, version } = account;
  return api.send((http) =>
    http.POST("/api/v1/accounts/{id}/archive", { params: { path: { id } }, body: { version } }),
  );
}

export { type Account, archiveAccount, listAccounts, type NewAccount, openAccount, renameAccount };
