// The calls of the Cards page (ADR 0017).
import { type Api, ifMatch, type Outcome, type Schemas } from "../../api/client.ts";
import type { Bank } from "../accounts/requests.ts";
import { everyPage } from "../organize/every-page.ts";

type Card = Schemas["CardResource"];
type NewCard = Schemas["RegisterCardBody"];
type CardTerms = Schemas["EditCardBody"];

// Every card, archived ones included, newest first.
function listCards(api: Api): Promise<Outcome<Card[]>> {
  return everyPage((query) => api.send((http) => http.GET("/cards", { params: { query } })));
}

// Every bank, archived ones too: a card keeps its bank, whose face it wears.
function listEveryBank(api: Api): Promise<Outcome<Bank[]>> {
  return everyPage((query) => api.send((http) => http.GET("/banks", { params: { query } })));
}

function registerCard(api: Api, body: NewCard): Promise<Outcome<Card>> {
  return api.send((http) => http.POST("/cards", { body }));
}

// A change to one card, at the version that was seen.
const seen = ({ id, version }: Card) => ({ path: { id }, header: ifMatch(version) });

function editCard(api: Api, card: Card, body: CardTerms): Promise<Outcome<Card>> {
  return api.send((http) => http.PUT("/cards/{id}/details", { params: seen(card), body }));
}

function changeCardIcon(api: Api, card: Card, icon: Card["icon"]): Promise<Outcome<Card>> {
  return api.send((http) => http.PUT("/cards/{id}/icon", { params: seen(card), body: { icon } }));
}

function changeCardColor(api: Api, card: Card, color: Card["color"]): Promise<Outcome<Card>> {
  return api.send((http) => http.PUT("/cards/{id}/color", { params: seen(card), body: { color } }));
}

function archiveCard(api: Api, card: Card): Promise<Outcome<Card>> {
  return api.send((http) => http.PUT("/cards/{id}/archived", { params: seen(card) }));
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
