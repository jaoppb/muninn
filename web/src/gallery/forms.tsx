import type { VNode } from "preact";
import { useState } from "preact/hooks";
import { DateField } from "../components/molecules/date-field.tsx";
import { Field } from "../components/molecules/field.tsx";
import { MoneyInput } from "../components/molecules/money-input.tsx";
import { SegmentedToggle } from "../components/molecules/segmented-toggle.tsx";
import { StepperField } from "../components/molecules/stepper-field.tsx";
import { Tooltip } from "../components/molecules/tooltip.tsx";
import { EntityPicker } from "../components/organisms/entity-picker.tsx";
import { Select } from "../components/organisms/select.tsx";
import { TagPicker } from "../components/organisms/tag-picker.tsx";
import type { Named } from "../components/shared/use-combobox.ts";
import type { Money } from "../i18n/money.ts";

const tags = [
  { id: "1", name: "mercado" },
  { id: "2", name: "casa" },
  { id: "3", name: "viagem" },
];
const places = [
  { id: "1", name: "Pão de Açúcar" },
  { id: "2", name: "Padaria Central" },
];
const accounts = [{ value: "1", label: "Nubank" }];
const states = [
  { suffix: "" },
  { suffix: " (error)", error: "Error message" },
  { suffix: " (disabled)", disabled: true },
];

function Inputs({ error, disabled = false, suffix }: (typeof states)[number]): VNode {
  const [text, setText] = useState("");
  const [amount, setAmount] = useState<Money>();
  const [account, setAccount] = useState("");
  const [date, setDate] = useState<string>();
  return (
    <div class="flex flex-col gap-4">
      <Field
        label={`Label${suffix}`}
        value={text}
        onChange={setText}
        error={error}
        input={{ placeholder: "Placeholder", disabled }}
      />
      <MoneyInput
        label={`Amount${suffix}`}
        currency="BRL"
        value={amount}
        onChange={setAmount}
        error={error}
        disabled={disabled}
      />
      <Select
        label={`Account${suffix}`}
        options={accounts}
        value={account}
        onChange={setAccount}
        error={error}
        disabled={disabled}
      />
      <DateField
        label={`Date${suffix}`}
        value={date}
        onChange={setDate}
        error={error}
        disabled={disabled}
      />
    </div>
  );
}

function Count({ error, disabled = false, suffix }: (typeof states)[number]): VNode {
  const [count, setCount] = useState({ last: 3, typed: undefined as string | undefined });
  return (
    <Tooltip text="Tooltip">
      <StepperField
        label={`Count${suffix}`}
        {...count}
        range={{ min: 1, max: 24 }}
        unit="×"
        names={{ less: `One less${suffix}`, more: `One more${suffix}` }}
        onChange={(last, typed) => setCount({ last, typed })}
        onLeave={() => undefined}
        error={error}
        disabled={disabled}
      />
    </Tooltip>
  );
}

function Pickers(): VNode {
  const [selected, setSelected] = useState<readonly Named[]>(tags.slice(0, 2));
  const [place, setPlace] = useState<Named>();
  return (
    <div class="grid items-start gap-4 md:grid-cols-3">
      <TagPicker
        options={tags}
        selected={selected}
        onChange={setSelected}
        onCreate={(name) => setSelected([...selected, { id: name, name }])}
      />
      <EntityPicker
        kind="place"
        options={places}
        selected={place}
        onChange={setPlace}
        onCreate={(name) => setPlace({ id: name, name })}
      />
      <EntityPicker
        kind="source"
        options={[]}
        selected={undefined}
        onChange={setPlace}
        onCreate={(name) => setPlace({ id: name, name })}
        error="Error message"
      />
    </div>
  );
}

function Forms(): VNode {
  const [kind, setKind] = useState<"expense" | "income">("expense");
  return (
    <>
      <SegmentedToggle
        label="Kind"
        value={kind}
        onChange={setKind}
        options={[
          { value: "expense", label: "Expense" },
          { value: "income", label: "Income" },
        ]}
      />
      <div class="grid items-start gap-4 md:grid-cols-3">
        {states.map((state) => (
          <Inputs key={state.suffix} {...state} />
        ))}
        {states.map((state) => (
          <Count key={state.suffix} {...state} />
        ))}
      </div>
      <Pickers />
    </>
  );
}

export { Forms };
