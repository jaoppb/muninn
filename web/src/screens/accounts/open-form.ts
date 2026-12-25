// The values of a new account, what is wrong with them, and sending them.
import { useState } from "preact/hooks";
import type { Failure } from "../../api/client.ts";
import { useApi } from "../../api/context.ts";
import { uuidV7 } from "../../api/uuid.ts";
import { iconOf, type Picked } from "../../components/shared/brand-aliases.ts";
import type { ColorKey } from "../../components/shared/color-catalogue.ts";
import { useI18n } from "../../i18n/context.ts";
import { minorDigits } from "../../i18n/currency.ts";
import { today } from "../../i18n/date.ts";
import { failureMessage } from "../messages.ts";
import { useForm } from "../use-form.ts";
import { usual } from "./currencies.ts";
import { type Account, type NewAccount, openAccount } from "./requests.ts";
import { useBanks } from "./use-banks.ts";

interface Values {
  name: string;
  bankId: string | undefined;
  // The icon picked: nothing yet suggests the brand of the bank's name.
  picked: Picked;
  color: ColorKey | null;
  currency: string;
  // `undefined` while the text is not an amount or a date.
  minorUnits: number | undefined;
  date: string | undefined;
}

type FieldName = "name" | "bank" | "currency" | "amount" | "date";

type Errors = Partial<Record<FieldName, string>>;

interface Callbacks {
  readonly onOpened: (account: Account) => void;
  // The account exists but the first answer was lost: the list has it.
  readonly onAlreadyOpen: () => void;
}

function useProblems(): (values: Values) => Errors {
  const { t } = useI18n();
  return ({ name, bankId, minorUnits, date }) => {
    const errors: Errors = {};
    if (name.trim() === "") {
      errors.name = t("account.name_required");
    }
    if (bankId === undefined) {
      errors.bank = t("account.bank_required");
    }
    if (minorUnits === undefined) {
      errors.amount = t("account.amount_invalid");
    }
    if (date === undefined) {
      errors.date = t("account.date_invalid");
    }
    return errors;
  };
}

// The field a refusal of the server is about.
function blamed(failure: Failure): FieldName | undefined {
  if (failure.kind !== "api") {
    return;
  }
  if (failure.code === "unknown_currency") {
    return "currency";
  }
  if (failure.code === "unknown_bank" || failure.code === "archived_bank") {
    return "bank";
  }
  if (failure.code !== "invalid_name") {
    return;
  }
  return "name";
}

function useValues() {
  const [values, setValues] = useState<Values>(() => ({
    name: "",
    bankId: undefined,
    picked: undefined,
    color: null,
    currency: usual,
    minorUnits: 0,
    date: today(),
  }));
  const change = <Key extends keyof Values>(key: Key, value: Values[Key]): void =>
    setValues((before) => ({ ...before, [key]: value }));
  // Minor units mean another amount in a currency with other decimals: start over.
  const changeCurrency = (currency: string): void =>
    setValues((before) => {
      const same = minorDigits(currency) === minorDigits(before.currency);
      return { ...before, currency, minorUnits: same ? before.minorUnits : 0 };
    });
  return { values, change, changeCurrency };
}

function useOpenForm({ onOpened, onAlreadyOpen }: Callbacks) {
  const api = useApi();
  const { t } = useI18n();
  const problems = useProblems();
  // One id for the dialog, so sending twice opens one account.
  const [id] = useState(() => uuidV7());
  const fields = useValues();
  const [errors, setErrors] = useState<Errors>({});
  const [alert, setAlert] = useState<Failure>();
  const refuse = (failure: Failure, field = blamed(failure)): void => {
    if (field === undefined) {
      setAlert(failure);
    } else {
      setErrors({ [field]: failureMessage(failure, t) });
    }
  };
  const banks = useBanks();
  const bank = banks.banks.find((found) => found.id === fields.values.bankId);
  const icon = iconOf(fields.values.picked, bank?.name ?? "");
  const send = async (body: NewAccount): Promise<boolean> => {
    const outcome = await openAccount(api, body);
    if (outcome.ok) {
      onOpened(outcome.data);
    } else if (outcome.failure.kind === "api" && outcome.failure.code === "already_exists") {
      onAlreadyOpen();
    } else {
      refuse(outcome.failure);
      // The bank chosen is gone or archived: offer what there is now.
      if (blamed(outcome.failure) === "bank") {
        fields.change("bankId", undefined);
        banks.load();
      }
    }
    return outcome.ok;
  };
  const form = useForm(async () => {
    const found = problems(fields.values);
    setErrors(found);
    setAlert(undefined);
    const { name, bankId, color, currency, minorUnits, date } = fields.values;
    const missing = bankId === undefined || minorUnits === undefined || date === undefined;
    if (Object.keys(found).length > 0 || missing) {
      return false;
    }
    const opening = { balance: { minorUnits, currency }, date };
    return await send({ id, name, bankId, look: { icon, color }, opening });
  });
  return { ...fields, banks, bank, icon, errors, alert, form };
}

export { useOpenForm };
