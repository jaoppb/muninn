import type { VNode } from "preact";
import { useState } from "preact/hooks";
import { ItemIcon } from "../components/atoms/item-icon.tsx";
import { PaymentIcon } from "../components/atoms/payment-icon.tsx";
import { TagChip } from "../components/atoms/tag-chip.tsx";
import { IconField } from "../components/organisms/icon-field.tsx";
import type { Picked } from "../components/shared/brand-aliases.ts";
import { type ColorKey, colorKeys } from "../components/shared/color-catalogue.ts";
import { brands } from "../components/shared/icon-catalogue.ts";

const kinds = ["account", "card", "place", "source", "tag"] as const;
const methods = ["pix", "boleto", "debit", "cash", "ted", "payroll"] as const;

function Field({ name }: { name: string }): VNode {
  const [value, setValue] = useState<Picked>(undefined);
  const [color, setColor] = useState<ColorKey | null>(null);
  return (
    <IconField
      kind="place"
      name={name}
      value={value}
      onChange={setValue}
      color={color}
      onColor={setColor}
    />
  );
}

function Icons(): VNode {
  return (
    <>
      <div class="flex flex-wrap gap-3">
        {kinds.map((kind) => (
          <ItemIcon key={kind} kind={kind} />
        ))}
        {brands.map((brand) => (
          <ItemIcon key={brand} kind="place" icon={brand} />
        ))}
      </div>
      <div class="flex flex-wrap items-center gap-3">
        {colorKeys.map((color) => (
          <span key={color} class="flex flex-col items-center gap-1">
            <ItemIcon kind="place" color={color} />
            <TagChip name={color} color={color} />
          </span>
        ))}
      </div>
      <div class="flex flex-wrap gap-4">
        {methods.map((method) => (
          <PaymentIcon key={method} method={method} />
        ))}
      </div>
      <div class="flex flex-wrap gap-4">
        <Field name="Padaria" />
        <Field name="Nubank" />
      </div>
    </>
  );
}

export { Icons };
