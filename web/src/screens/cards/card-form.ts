// Sending a new card, or the changes of one.
import { useState } from "preact/hooks";
import type { Failure, Outcome } from "../../api/client.ts";
import { useApi } from "../../api/context.ts";
import { uuidV7 } from "../../api/uuid.ts";
import { iconOf } from "../../components/shared/brand-aliases.ts";
import { useI18n } from "../../i18n/context.ts";
import type { Bank } from "../accounts/requests.ts";
import { useBanks } from "../accounts/use-banks.ts";
import { failureMessage } from "../messages.ts";
import { useForm } from "../use-form.ts";
import { type FieldName, problemsOf, termsOf, useCardValues, type Values } from "./card-values.ts";
import {
  type Card,
  changeCardColor,
  changeCardIcon,
  changeCardRule,
  editCard,
  registerCard,
} from "./requests.ts";

type Errors = Partial<Record<FieldName, string>>;

interface Settings {
  // The card being edited; none when one is added.
  readonly card?: Card | undefined;
  // Every bank, which holds the card's own when it is archived.
  readonly banks?: readonly Bank[] | undefined;
  readonly onSaved: (card: Card) => void;
  // A step was saved and another is still to be.
  readonly onProgress?: ((card: Card) => void) | undefined;
  // What is listed is out of date.
  readonly onStale: () => void;
}

// The field a refusal of the server is about.
const blamed: ReadonlyMap<string, FieldName> = new Map([
  ["invalid_name", "name"],
  ["unknown_bank", "bank"],
  ["archived_bank", "bank"],
  ["unknown_card_product", "product"],
  ["invalid_last_four", "digits"],
  ["invalid_amount", "limit"],
  ["unknown_currency", "currency"],
]);

// The banks offered: the active ones, and the one the card already has.
function useOffered({ card, banks: every }: Settings) {
  const banks = useBanks();
  const own = every?.find((bank) => bank.id === card?.issuer.bank.id);
  const missing = own !== undefined && !banks.banks.some((bank) => bank.id === own.id);
  return missing ? { ...banks, banks: [...banks.banks, own] } : banks;
}

interface Look {
  readonly icon: Card["look"]["icon"];
  readonly values: Values;
}

type Step = (card: Card) => Promise<Outcome<Card>> | undefined;

// The icon, the color and the refund rule when they differ, each at the version the one before
// answered.
function useRest(onProgress: Settings["onProgress"]) {
  const api = useApi();
  return async (first: Outcome<Card>, { icon, values }: Look): Promise<Outcome<Card>> => {
    const { color, rule } = values;
    const steps: readonly Step[] = [
      (card) => (icon === card.look.icon ? undefined : changeCardIcon(api, card, icon)),
      (card) => (color === card.look.color ? undefined : changeCardColor(api, card, color)),
      (card) => (rule === card.installmentRefund ? undefined : changeCardRule(api, card, rule)),
    ];
    // One after the other: each is sent at the version the one before answered.
    return await steps.reduce(async (before, step) => {
      const saved = await before;
      const next = saved.ok ? step(saved.data) : undefined;
      if (!saved.ok || next === undefined) {
        return saved;
      }
      onProgress?.(saved.data);
      return await next;
    }, Promise.resolve(first));
  };
}

// The terms first, then what has an address of its own.
function useSave(settings: Settings) {
  const api = useApi();
  const [id] = useState(() => uuidV7());
  const rest = useRest(settings.onProgress);
  return async (values: Values, bankId: string, icon: Card["look"]["icon"]) => {
    const { card } = settings;
    const terms = termsOf(values, bankId);
    if (card === undefined) {
      const look = { icon, color: values.color };
      return await registerCard(api, { id, ...terms, look, installmentRefund: values.rule });
    }
    return rest(await editCard(api, card, terms), { icon, values });
  };
}

function useRefusals() {
  const { t } = useI18n();
  const [errors, setErrors] = useState<Errors>({});
  const [alert, setAlert] = useState<string>();
  const check = (values: Values): boolean => {
    const found = Object.entries(problemsOf(values));
    setErrors(Object.fromEntries(found.map(([field, key]) => [field, t(key)])));
    setAlert(undefined);
    return found.length === 0;
  };
  const refuse = (failure: Failure): void => {
    const code = failure.kind === "api" ? failure.code : "";
    const field = blamed.get(code);
    const stale = code === "version_conflict" || code === "precondition_failed";
    if (field === undefined) {
      setAlert(stale ? t("cards.changed_elsewhere") : failureMessage(failure, t));
    } else {
      setErrors({ [field]: failureMessage(failure, t) });
    }
  };
  return { errors, alert, check, refuse };
}

function useCardForm(settings: Settings) {
  const fields = useCardValues(settings.card);
  const { errors, alert, check, refuse } = useRefusals();
  const banks = useOffered(settings);
  const bank = banks.banks.find((found) => found.id === fields.values.bankId);
  const icon = iconOf(fields.values.picked, bank?.name ?? "");
  const save = useSave(settings);
  const form = useForm(async () => {
    const { bankId } = fields.values;
    if (!check(fields.values) || bankId === undefined) {
      return false;
    }
    const outcome = await save(fields.values, bankId, icon);
    if (outcome.ok) {
      settings.onSaved(outcome.data);
      return true;
    }
    const { failure } = outcome;
    if (failure.kind === "api" && failure.code === "already_exists") {
      settings.onStale();
      return true;
    }
    refuse(failure);
    if (failure.kind === "api" && failure.code === "precondition_failed") {
      settings.onStale();
    }
    return false;
  });
  return {
    ...fields,
    banks,
    bank,
    icon,
    errors,
    alert,
    form,
    editing: settings.card !== undefined,
  };
}

type CardForm = ReturnType<typeof useCardForm>;

export { type CardForm, type Settings, useCardForm };
