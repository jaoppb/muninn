// The calls of the bank accounts screen (ADR 0011).
import type { Api, Outcome, Schemas } from "../../api/client.ts";

type Account = Schemas["AccountResource"];
type NewAccount = Schemas["OpenAccountBody"];
type NewBank = Schemas["CreateBankBody"];

const pageSize = 100;

// Every account, newest first: the list is shown whole, so each page asks for the next.
async function listAccounts(api: Api, cursor?: string): Promise<Outcome<Account[]>> {
  const query = { limit: pageSize, ...(cursor === undefined ? {} : { cursor }) };
  const page = await api.send((http) => http.GET("/accounts", { params: { query } }));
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

// The id of the person's bank called `name`, ignoring case and accents, made when they have
// none. It stands in until the dialog picks a bank (#146).
async function bankCalled(api: Api, { id, name }: NewBank): Promise<Outcome<string>> {
  const tidy = name.trim().replace(/\s+/gu, " ");
  const query = { search: tidy, limit: pageSize };
  const found = await api.send((http) => http.GET("/banks", { params: { query } }));
  if (!found.ok) {
    return found;
  }
  const same = found.data.items.find(
    (bank) => bank.name.localeCompare(tidy, undefined, { sensitivity: "base" }) === 0,
  );
  if (same !== undefined) {
    return { ok: true, data: same.id };
  }
  const body = { id, name: tidy };
  const made = await api.send((http) => http.POST("/banks", { body }));
  return made.ok ? { ok: true, data: made.data.id } : made;
}

function openAccount(api: Api, body: NewAccount): Promise<Outcome<Account>> {
  return api.send((http) => http.POST("/accounts", { body }));
}

function renameAccount(api: Api, account: Account, name: string): Promise<Outcome<Account>> {
  const { id, version } = account;
  return api.send((http) =>
    http.POST("/accounts/{id}/rename", {
      params: { path: { id } },
      body: { name, version },
    }),
  );
}

function archiveAccount(api: Api, account: Account): Promise<Outcome<Account>> {
  const { id, version } = account;
  return api.send((http) =>
    http.POST("/accounts/{id}/archive", { params: { path: { id } }, body: { version } }),
  );
}

export {
  type Account,
  archiveAccount,
  bankCalled,
  listAccounts,
  type NewAccount,
  openAccount,
  renameAccount,
};
