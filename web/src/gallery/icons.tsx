import type { VNode } from "preact";
import { useState } from "preact/hooks";
import { ItemIcon } from "../components/atoms/item-icon.tsx";
import { PaymentIcon } from "../components/atoms/payment-icon.tsx";
import { IconField } from "../components/organisms/icon-field.tsx";
import type { Picked } from "../components/shared/brand-aliases.ts";
import { brands } from "../components/shared/icon-catalogue.ts";

const kinds = ["account", "card", "place", "source", "tag"] as const;
const methods = ["pix", "boleto", "debit", "cash", "ted"] as const;

function Field({ name }: { name: string }): VNode {
  const [value, setValue] = useState<Picked>(undefined);
  return <IconField kind="place" name={name} value={value} onChange={setValue} />;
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
