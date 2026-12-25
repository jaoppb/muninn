// The calls of the Cards page (ADR 0017).
import { type Api, type Outcome, type Schemas, seenParams } from "../../api/client.ts";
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

// A card as its look is resolved: its own, over its bank's.
const bankedOf = ({ look, issuer }: Card) => ({ look, bank: issuer.bank });

function registerCard(api: Api, body: NewCard): Promise<Outcome<Card>> {
  return api.send((http) => http.POST("/cards", { body }));
}

function editCard(api: Api, card: Card, body: CardTerms): Promise<Outcome<Card>> {
  return api.send((http) => http.PUT("/cards/{id}/details", { params: seenParams(card), body }));
}

function changeCardIcon(api: Api, card: Card, icon: Card["look"]["icon"]): Promise<Outcome<Card>> {
  return api.send((http) =>
    http.PUT("/cards/{id}/icon", { params: seenParams(card), body: { icon } }),
  );
}

function changeCardColor(
  api: Api,
  card: Card,
  color: Card["look"]["color"],
): Promise<Outcome<Card>> {
  return api.send((http) =>
    http.PUT("/cards/{id}/color", { params: seenParams(card), body: { color } }),
  );
}

function changeCardRule(
  api: Api,
  card: Card,
  installmentRefund: Card["installmentRefund"],
): Promise<Outcome<Card>> {
  return api.send((http) =>
    http.PUT("/cards/{id}/installment-refund", {
      params: seenParams(card),
      body: { installmentRefund },
    }),
  );
}

function archiveCard(api: Api, card: Card): Promise<Outcome<Card>> {
  return api.send((http) => http.PUT("/cards/{id}/archived", { params: seenParams(card) }));
}

export {
  archiveCard,
  bankedOf,
  type Card,
  type CardTerms,
  changeCardColor,
  changeCardIcon,
  changeCardRule,
  editCard,
  listCards,
  listEveryBank,
  type NewCard,
  registerCard,
};
