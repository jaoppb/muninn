import type { Money } from "../i18n/money.ts";

// The data components are given.
interface Option {
  value: string;
  label: string;
}

interface Segment<Value extends string> {
  value: Value;
  label: string;
}

interface Action {
  label: string;
  onSelect: () => void;
}

interface Entry {
  kind: "expense" | "income";
  // `YYYY-MM-DD`.
  date: string;
  // The place of an expense or the source of an income.
  name: string;
  account: string;
  tags: readonly string[];
  // Positive: the kind carries the sign.
  amount: Money;
  voided?: boolean;
}

// What a control needs to be named and described by its field.
interface ControlProps {
  id: string;
  "aria-invalid": boolean;
  "aria-describedby": string | undefined;
}

export type { Action, ControlProps, Entry, Option, Segment };
