// The values of a payment, what is wrong with them, and sending it.
import { useState } from "preact/hooks";
import type { Failure } from "../../api/client.ts";
import { useApi } from "../../api/context.ts";
import { uuidV7 } from "../../api/uuid.ts";
import { useI18n } from "../../i18n/context.ts";
import { today } from "../../i18n/date.ts";
import type { Account } from "../accounts/requests.ts";
import { failureMessage } from "../messages.ts";
import { useForm } from "../use-form.ts";
import { payStatement, type Seen } from "./statement-requests.ts";

type FieldName = "account" | "amount" | "carry" | "date";

type Errors = Partial<Record<FieldName, string>>;

interface Values {
  accountId: string | undefined;
  // `undefined` while the text is not an amount or a date.
  amount: number | undefined;
  carry: number | undefined;
  // Empty carries nothing; text that is not an amount is refused.
  carryText: string;
  date: string | undefined;
}

interface Settings {
  readonly seen: Seen;
  // The active accounts in the card's currency.
  readonly accounts: readonly Account[];
  readonly onPaid: () => void;
  // The statement moved: read it again.
  readonly onStale: () => Promise<void>;
}

// The field a refusal of the server is about.
const blamed: ReadonlyMap<string, FieldName> = new Map([
  ["unknown_account", "account"],
  ["account_archived", "account"],
  ["payment_exceeds_outstanding", "amount"],
  ["invalid_amount", "amount"],
  ["carry_below_remainder", "carry"],
  ["payment_date_outside_statement", "date"],
  ["carry_before_closing", "carry"],
]);

function useValues({ seen, accounts }: Settings) {
  const { statement } = seen;
  // Before it closes, nothing is carried.
  const early = statement.status === "open";
  const [values, setValues] = useState<Values>(() => {
    const suggested = accounts.find((account) => account.id === statement.suggestedAccountId);
    return {
      accountId: (suggested ?? (accounts.length === 1 ? accounts[0] : undefined))?.id,
      amount: statement.amounts.outstanding.minorUnits,
      carry: undefined,
      carryText: "",
      date: today(),
    };
  });
  const change = (next: Partial<Values>): void => setValues((before) => ({ ...before, ...next }));
  const { amount } = values;
  // Only a part payment leaves something to carry.
  const part = !early && amount !== undefined && amount < statement.amounts.outstanding.minorUnits;
  return { values, change, part, early };
}

function usePayForm(settings: Settings) {
  const api = useApi();
  const { t } = useI18n();
  const fields = useValues(settings);
  // One id for the dialog, so sending twice pays once.
  const [id] = useState(() => uuidV7());
  const [errors, setErrors] = useState<Errors>({});
  const [alert, setAlert] = useState<string>();
  const check = ({ accountId, amount, carry, carryText, date }: Values): Errors => {
    const found: Errors = {};
    if (accountId === undefined) {
      found.account = t("entry.account_required");
    }
    if (amount === undefined || amount <= 0) {
      found.amount = t("error.invalid_amount");
    }
    if (fields.part && carryText.trim() !== "" && carry === undefined) {
      found.carry = t("account.amount_invalid");
    }
    if (date === undefined) {
      found.date = t("account.date_invalid");
    }
    return found;
  };
  const refuse = async (failure: Failure): Promise<void> => {
    const field = failure.kind === "api" ? blamed.get(failure.code) : undefined;
    if (field === undefined) {
      setAlert(failureMessage(failure, t));
      await settings.onStale();
    } else {
      const outside = fields.early && field === "date";
      setErrors({
        [field]: outside ? t("payment.early_date_outside") : failureMessage(failure, t),
      });
    }
  };
  const form = useForm(async () => {
    const found = check(fields.values);
    setErrors(found);
    setAlert(undefined);
    const { accountId = "", amount = 0, carry, date = "" } = fields.values;
    if (Object.keys(found).length > 0) {
      return false;
    }
    const { currency } = settings.seen.statement.amounts.total;
    const money = (minorUnits: number) => ({ minorUnits, currency });
    const carried = fields.part && carry !== undefined ? { carry: money(carry) } : {};
    const payment = { id, accountId, amount: money(amount), date, ...carried };
    const outcome = await payStatement(api, settings.seen, payment);
    const done =
      outcome.ok || (outcome.failure.kind === "api" && outcome.failure.code === "already_exists");
    if (done) {
      settings.onPaid();
    } else {
      await refuse(outcome.failure);
    }
    return done;
  });
  return { ...fields, errors, alert, form };
}

export { type Settings, usePayForm };
