// The calls of the bank accounts screen (ADR 0017).
import { type Api, type Outcome, type Schemas, seenParams } from "../../api/client.ts";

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
  readonly look: Account["look"];
}

// An account or a card: its own look, over its bank's.
type Banked = Looks & { readonly bank: Looks };

function shownIcon({ look, bank }: Banked): Account["look"]["icon"] {
  return look.icon ?? bank.look.icon;
}

// Its own color; without one, a borrowed bank icon keeps the bank's.
function shownColor({ look, bank }: Banked): Account["look"]["color"] {
  return look.color ?? (look.icon === null ? bank.look.color : null);
}

function openAccount(api: Api, body: NewAccount): Promise<Outcome<Account>> {
  return api.send((http) => http.POST("/accounts", { body }));
}

function renameAccount(api: Api, account: Account, name: string): Promise<Outcome<Account>> {
  return api.send((http) =>
    http.PUT("/accounts/{id}/name", { params: seenParams(account), body: { name } }),
  );
}

function changeIcon(
  api: Api,
  account: Account,
  icon: Account["look"]["icon"],
): Promise<Outcome<Account>> {
  return api.send((http) =>
    http.PUT("/accounts/{id}/icon", { params: seenParams(account), body: { icon } }),
  );
}

function changeColor(
  api: Api,
  account: Account,
  color: Account["look"]["color"],
): Promise<Outcome<Account>> {
  return api.send((http) =>
    http.PUT("/accounts/{id}/color", { params: seenParams(account), body: { color } }),
  );
}

function archiveAccount(api: Api, account: Account): Promise<Outcome<Account>> {
  return api.send((http) => http.PUT("/accounts/{id}/archived", { params: seenParams(account) }));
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
