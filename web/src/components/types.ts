import type { VNode } from "preact";
import type { Money } from "../i18n/money.ts";
import type { Picked } from "./shared/brand-aliases.ts";
import type { ColorKey } from "./shared/color-catalogue.ts";
import type { IconKey } from "./shared/icon-catalogue.ts";

// The data components are given.
interface Side {
  name: string;
  icon?: IconKey | null | undefined;
  color?: ColorKey | null | undefined;
}

interface Option {
  value: string;
  label: string;
  // Beside the label, where the control draws one.
  icon?: VNode;
}

// A choice drawn with its icon.
interface IconOption extends Option {
  icon: VNode;
}

interface Segment<Value extends string> {
  value: Value;
  label: string;
}

interface Action {
  label: string;
  onSelect: () => void;
}

interface Tag {
  name: string;
  icon?: IconKey | null | undefined;
  color?: ColorKey | null | undefined;
}

interface Entry {
  kind: "expense" | "income";
  // `YYYY-MM-DD`.
  date: string;
  // The place of an expense or the source of an income.
  name: string;
  // The icon and color of the place or source.
  icon?: IconKey | null | undefined;
  color?: ColorKey | null | undefined;
  account: string;
  accountIcon?: IconKey | null | undefined;
  accountColor?: ColorKey | null | undefined;
  // Paid with a credit card: `account` then says so, and draws a card.
  onCard?: boolean;
  tags: readonly Tag[];
  // Positive: the kind carries the sign.
  amount: Money;
  voided?: boolean;
}

interface Transfer {
  // `YYYY-MM-DD`.
  date: string;
  // The two accounts.
  from: Side;
  to: Side;
  tags: readonly Tag[];
  amount: Money;
  voided?: boolean;
}

// What a control needs to be named and described by its field.
interface ControlProps {
  id: string;
  "aria-invalid": boolean;
  "aria-describedby": string | undefined;
}

// Why it was not accepted: on the name, or about the whole request.
interface Refusal {
  readonly field?: string;
  readonly alert?: string;
  // Offered when an archived item holds the name; `picked` and `color` are the dialog's.
  readonly restore?: (
    picked: Picked,
    color: ColorKey | null | undefined,
  ) => Promise<Refusal | undefined>;
}

export type { Action, ControlProps, Entry, IconOption, Option, Refusal, Segment, Tag, Transfer };
