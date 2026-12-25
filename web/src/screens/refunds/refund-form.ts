// The values of a refund, what is wrong with them, and sending it.
import { useState } from "preact/hooks";
import type { Failure, Outcome } from "../../api/client.ts";
import { useApi } from "../../api/context.ts";
import { uuidV7 } from "../../api/uuid.ts";
import { useI18n } from "../../i18n/context.ts";
import { today } from "../../i18n/date.ts";
import type { Money } from "../../i18n/money.ts";
import { useForm } from "../use-form.ts";
import { moved, refundFailure } from "./failure.ts";
import type { Rule } from "./requests.ts";
import { amendRefund, type Refund, readRefund, registerRefund } from "./requests.ts";
import type { Refunded } from "./use-refunded.ts";

interface Values {
  // `undefined` while the text is not an amount or a date.
  minorUnits: number | undefined;
  date: string | undefined;
  rule: Rule;
  note: string;
}

type FieldName = "amount" | "date" | "note";

type Errors = Partial<Record<FieldName, string>>;

interface Settings {
  readonly found: Refunded;
  readonly onSaved: () => void;
}

// The field a refusal of the server is about.
const blamed: ReadonlyMap<string, FieldName> = new Map([
  ["invalid_amount", "amount"],
  ["refund_exceeds_purchase", "amount"],
  ["refund_before_purchase", "date"],
  ["invalid_note", "note"],
]);

// What can still be refunded: an amended refund gives its own amount back first.
function leftOf({ purchase, refund }: Refunded): Money {
  const { currency } = purchase.value;
  const paid = purchase.paidFrom;
  const left = paid.type === "credit_card" ? paid.refunds.refundable.minorUnits : 0;
  return { minorUnits: left + (refund?.value.minorUnits ?? 0), currency };
}

function valuesOf(found: Refunded): Values {
  const { refund, rule } = found;
  return {
    minorUnits: refund?.value.minorUnits ?? leftOf(found).minorUnits,
    date: refund?.date ?? today(),
    rule: refund?.installmentRefund ?? rule,
    note: refund?.note ?? "",
  };
}

// A new refund has one id for the dialog, so sending twice records it once. An amended one is
// sent at the version last read.
function useSend(found: Refunded) {
  const api = useApi();
  const [id] = useState(() => uuidV7());
  const [seen, setSeen] = useState(found.refund);
  const send = (values: Values): Promise<Outcome<Refund>> => {
    const { minorUnits = 0, date = "", rule, note } = values;
    const value = { minorUnits, currency: found.purchase.value.currency };
    const body = { value, date, installmentRefund: rule, note: note.trim() || null };
    return seen === undefined
      ? registerRefund(api, { id, expenseId: found.purchase.id, ...body })
      : amendRefund(api, seen, body);
  };
  const reread = async (): Promise<void> => {
    const latest = seen === undefined ? undefined : await readRefund(api, seen.id);
    if (latest?.ok) {
      setSeen(latest.data);
    }
  };
  return { send, reread };
}

function useRefusals() {
  const { t } = useI18n();
  const [errors, setErrors] = useState<Errors>({});
  const [alert, setAlert] = useState<string>();
  const check = ({ minorUnits, date }: Values): boolean => {
    const found: Errors = {};
    if (minorUnits === undefined || minorUnits <= 0) {
      found.amount = t("error.invalid_amount");
    }
    if (date === undefined) {
      found.date = t("account.date_invalid");
    }
    setErrors(found);
    setAlert(undefined);
    return Object.keys(found).length === 0;
  };
  const refuse = (failure: Failure): void => {
    const field = failure.kind === "api" ? blamed.get(failure.code) : undefined;
    if (field === undefined) {
      setAlert(moved(failure) ? t("refunds.changed") : refundFailure(failure, t));
    } else {
      setErrors({ [field]: refundFailure(failure, t) });
    }
  };
  return { errors, alert, check, refuse };
}

// The server has it: either it said so now, or an earlier answer was lost.
const accepted = (outcome: Outcome<Refund>): boolean =>
  outcome.ok || (outcome.failure.kind === "api" && outcome.failure.code === "already_exists");

function useRefundForm({ found, onSaved }: Settings) {
  const [values, setValues] = useState(() => valuesOf(found));
  const change = (next: Partial<Values>): void => setValues((before) => ({ ...before, ...next }));
  const { errors, alert, check, refuse } = useRefusals();
  const { send, reread } = useSend(found);
  const form = useForm(async () => {
    if (!check(values)) {
      return false;
    }
    const outcome = await send(values);
    if (accepted(outcome)) {
      onSaved();
      return true;
    }
    if (!outcome.ok) {
      if (moved(outcome.failure)) {
        await reread();
      }
      refuse(outcome.failure);
    }
    return false;
  });
  return { values, change, errors, alert, form };
}

type RefundForm = ReturnType<typeof useRefundForm>;

export { leftOf, type RefundForm, useRefundForm };
