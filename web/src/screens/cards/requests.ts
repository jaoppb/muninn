// The calls of the Cards page (ADR 0011).
import type { Api, Outcome, Schemas } from "../../api/client.ts";
import type { Bank } from "../accounts/requests.ts";
import { everyPage } from "./every-page.ts";

type Card = Schemas["CardResource"];
type NewCard = Schemas["RegisterCardBody"];
type CardTerms = Omit<Schemas["EditCardBody"], "version">;

const pageSize = 100;

const paged = (cursor: string | undefined) => ({
  limit: pageSize,
  ...(cursor === undefined ? {} : { cursor }),
});

// Every card, archived ones included, newest first.
function listCards(api: Api): Promise<Outcome<Card[]>> {
  return everyPage((cursor) =>
    api.send((http) => http.GET("/cards", { params: { query: paged(cursor) } })),
  );
}

// Every bank, archived ones too: a card keeps its bank, whose face it wears.
function listEveryBank(api: Api): Promise<Outcome<Bank[]>> {
  return everyPage((cursor) =>
    api.send((http) => http.GET("/banks", { params: { query: paged(cursor) } })),
  );
}

function registerCard(api: Api, body: NewCard): Promise<Outcome<Card>> {
  return api.send((http) => http.POST("/cards", { body }));
}

const pathOf = ({ id }: Card) => ({ params: { path: { id } } });

function editCard(api: Api, card: Card, terms: CardTerms): Promise<Outcome<Card>> {
  const body = { ...terms, version: card.version };
  return api.send((http) => http.POST("/cards/{id}/edit", { ...pathOf(card), body }));
}

function changeCardIcon(api: Api, card: Card, icon: Card["icon"]): Promise<Outcome<Card>> {
  const body = { icon, version: card.version };
  return api.send((http) => http.POST("/cards/{id}/change-icon", { ...pathOf(card), body }));
}

function changeCardColor(api: Api, card: Card, color: Card["color"]): Promise<Outcome<Card>> {
  const body = { color, version: card.version };
  return api.send((http) => http.POST("/cards/{id}/change-color", { ...pathOf(card), body }));
}

function archiveCard(api: Api, card: Card): Promise<Outcome<Card>> {
  const body = { version: card.version };
  return api.send((http) => http.POST("/cards/{id}/archive", { ...pathOf(card), body }));
}

export {
  archiveCard,
  type Card,
  type CardTerms,
  changeCardColor,
  changeCardIcon,
  editCard,
  listCards,
  listEveryBank,
  type NewCard,
  registerCard,
};
