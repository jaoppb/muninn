// The Figma `Card option` grid: which card of the bank it is.
import type { VNode } from "preact";
import { useId } from "preact/hooks";
import { useI18n } from "../../i18n/context.ts";
import { Icon } from "../atoms/icon.tsx";
import { CardThumbnail } from "../molecules/card-face.tsx";
import type { CardLook } from "../types.ts";

interface Props {
  // The bank's own drawings; `product` is replaced by each option's.
  drawn: CardLook;
  products: readonly { key: string; name: string }[];
  // `null` is "Other card".
  value: string | null;
  onChange: (value: string | null) => void;
  error?: string | undefined;
  disabled?: boolean;
}

interface OptionProps extends Props {
  product: { key: string; name: string } | undefined;
  group: string;
}

function Option({ drawn, value, onChange, disabled, product, group }: OptionProps): VNode {
  const { t } = useI18n();
  const key = product?.key ?? null;
  const chosen = key === value;
  return (
    <label
      class={`relative flex w-20.5 cursor-pointer flex-col items-center gap-1.5 rounded-md border p-1 pt-2 text-center text-label text-text-primary has-focus-visible:outline-2 has-focus-visible:outline-accent-graphic ${chosen ? "border-accent-graphic bg-accent-subtle" : "border-border-default"}`}
    >
      <input
        type="radio"
        class="sr-only"
        name={group}
        checked={chosen}
        disabled={disabled}
        onChange={(): void => onChange(key)}
      />
      {product === undefined ? (
        <span aria-hidden="true" class="h-11.5 w-18 rounded-sm bg-bg-subtle" />
      ) : (
        <CardThumbnail {...drawn} product={product} />
      )}
      {product?.name ?? t("cards.other")}
      {chosen ? (
        <span class="absolute top-0.5 right-0.5 rounded-full bg-accent-solid text-accent-on">
          <Icon name="check" class="size-4" />
        </span>
      ) : null}
    </label>
  );
}

function CardOptions(props: Props): VNode {
  const { t } = useI18n();
  const group = useId();
  const { products, error } = props;
  return (
    <fieldset class="flex flex-col gap-1" aria-describedby={error && `${group}-error`}>
      <legend class="mb-1 text-label text-text-primary">{t("cards.which")}</legend>
      <div class="flex flex-wrap gap-2">
        {products.map((product) => (
          <Option key={product.key} {...props} product={product} group={group} />
        ))}
        <Option {...props} product={undefined} group={group} />
      </div>
      {error === undefined ? null : (
        <p id={`${group}-error`} class="text-label text-danger-solid">
          {error}
        </p>
      )}
    </fieldset>
  );
}

export { CardOptions };
