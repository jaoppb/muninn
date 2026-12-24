// The calls of the bank accounts screen (ADR 0011).
import type { Api, Outcome, Schemas } from "../../api/client.ts";

type Account = Schemas["AccountResource"];
type NewAccount = Schemas["OpenAccountBody"];
type NewBank = Schemas["CreateBankBody"];
type Bank = Schemas["BankResource"];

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

// The active banks, to pick one from: every page, as the picker searches them here.
async function listBanks(api: Api, cursor?: string): Promise<Outcome<Bank[]>> {
  const from = cursor === undefined ? {} : { cursor };
  const query = { archived: false, limit: pageSize, ...from };
  const page = await api.send((http) => http.GET("/banks", { params: { query } }));
  if (!page.ok) {
    return page;
  }
  const { items, next } = page.data;
  if (next === null) {
    return { ok: true, data: items };
  }
  const rest = await listBanks(api, next);
  return rest.ok ? { ok: true, data: [...items, ...rest.data] } : rest;
}

function createBank(api: Api, body: NewBank): Promise<Outcome<Bank>> {
  return api.send((http) => http.POST("/banks", { body }));
}

// What an account is drawn with: its own icon, else its bank's. `null` is the kind's default.
interface Looks {
  readonly icon: Account["icon"];
  readonly color: Account["color"];
}

// An account or a card: its own look, over its bank's.
type Banked = Looks & { readonly bank: Looks };

function shownIcon({ icon, bank }: Banked): Account["icon"] {
  return icon ?? bank.icon;
}

// Its own color; without one, a borrowed bank icon keeps the bank's.
function shownColor({ icon, color, bank }: Banked): Account["color"] {
  return color ?? (icon === null ? bank.color : null);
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

function changeIcon(api: Api, account: Account, icon: Account["icon"]): Promise<Outcome<Account>> {
  const { id, version } = account;
  return api.send((http) =>
    http.POST("/accounts/{id}/change-icon", {
      params: { path: { id } },
      body: { icon, version },
    }),
  );
}

function changeColor(
  api: Api,
  account: Account,
  color: Account["color"],
): Promise<Outcome<Account>> {
  const { id, version } = account;
  return api.send((http) =>
    http.POST("/accounts/{id}/change-color", {
      params: { path: { id } },
      body: { color, version },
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
  type Bank,
  changeColor,
  changeIcon,
  createBank,
  listAccounts,
  listBanks,
  type NewAccount,
  openAccount,
  renameAccount,
  shownColor,
  shownIcon,
};
