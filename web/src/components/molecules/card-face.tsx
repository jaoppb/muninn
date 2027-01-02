// The Figma `Credit card` and `Card thumbnail`: what a card looks like.
import type { ComponentChildren, VNode } from "preact";
import { useI18n } from "../../i18n/context.ts";
import { formatMoney, formatShortMoney, type Money, shortened } from "../../i18n/money.ts";
import { CardMark } from "../atoms/card-mark.tsx";
import { ItemIcon } from "../atoms/item-icon.tsx";
import { designOf } from "../shared/card-designs.ts";
import type { CardLook, FilledCard } from "../types.ts";

const blank = "—";

const faceOf = ({ bank, known, product }: CardLook): string =>
  bank === undefined ? "none" : designOf(known, product?.key).face;

// Lines over the face, as some drawings have.
function Pattern({ face }: { face: string }): VNode | null {
  if (!face.startsWith("ourocard")) {
    return null;
  }
  return (
    <svg aria-hidden="true" class="absolute inset-0 size-full opacity-30" viewBox="0 0 340 214">
      <path d="M190 0L262 68Q275 80 290 76L340 62" fill="none" stroke="currentColor" />
    </svg>
  );
}

function Logo(props: CardLook): VNode {
  const { bank, known, product, icon, color } = props;
  if (bank === undefined) {
    return <span class="size-10 rounded-md border border-current border-dashed" />;
  }
  const { mark } = designOf(known, product?.key);
  return mark === undefined ? (
    <ItemIcon kind="card" icon={icon} color={color} />
  ) : (
    <CardMark mark={mark} />
  );
}

function labelOf({ known, product }: CardLook): string | undefined {
  const { label } = designOf(known, product?.key);
  return label === undefined ? product?.name : (label ?? undefined);
}

function Top(props: FilledCard): VNode {
  const { bank, lastFour } = props;
  return (
    <span class="relative flex h-10.5 items-center justify-between gap-2">
      <span class="flex min-w-0 items-center gap-2.5">
        <Logo {...props} />
        <span class="truncate text-body">{labelOf(props)}</span>
        <span class="sr-only">{bank}</span>
      </span>
      <span class="shrink-0 font-display text-title tabular-nums">
        {lastFour === undefined ? "" : `•••• ${lastFour}`}
      </span>
    </span>
  );
}

// A screen reader hears the amount whole.
function Limit({ limit }: { limit: Money }): VNode {
  const { locale } = useI18n();
  if (!shortened(limit)) {
    return <>{formatMoney(limit, locale)}</>;
  }
  return (
    <>
      <span aria-hidden="true">{formatShortMoney(limit, locale)}</span>
      <span class="sr-only">{formatMoney(limit, locale)}</span>
    </>
  );
}

interface TermProps {
  label: string;
  value: ComponentChildren;
  end?: boolean;
}

function Term({ label, value, end = false }: TermProps) {
  return (
    <span class={`flex flex-col gap-0.5 ${end ? "items-end" : "items-start"}`}>
      <span class="text-label">{label}</span>
      <span class="text-body-strong tabular-nums">{value}</span>
    </span>
  );
}

function Terms({ limit, closingDay, dueDay }: FilledCard): VNode {
  const { t } = useI18n();
  const day = (value: number | undefined): string =>
    value === undefined ? blank : t("cards.day", { day: value });
  return (
    <span class="relative flex justify-between gap-3">
      <Term
        label={t("cards.limit")}
        value={limit === undefined ? blank : <Limit limit={limit} />}
      />
      <Term label={t("cards.closes")} value={day(closingDay)} />
      <Term label={t("cards.due")} value={day(dueDay)} end={true} />
    </span>
  );
}

// The whole face. It is made of spans, so that it can be the content of a button.
function CardFace(props: FilledCard): VNode {
  const face = faceOf(props);
  return (
    <span
      data-face={face}
      class="card-face relative flex h-53.5 w-full flex-col justify-between overflow-hidden rounded-lg p-5 text-left"
    >
      <Pattern face={face} />
      <Top {...props} />
      <span class="relative truncate font-display text-title">{props.name}</span>
      <Terms {...props} />
    </span>
  );
}

// The small card of an option or of an archived row.
function CardThumbnail(props: CardLook): VNode {
  const { bank, known, product, icon, color } = props;
  const mark = bank === undefined ? undefined : designOf(known, product?.key).mark;
  return (
    <span
      aria-hidden="true"
      data-face={faceOf(props)}
      class="card-face flex h-11.5 w-18 shrink-0 items-start overflow-hidden rounded-sm p-1.5"
    >
      {bank !== undefined && mark === undefined ? (
        <ItemIcon kind="card" icon={icon} color={color} size="inline" />
      ) : null}
      {mark === undefined ? null : <CardMark mark={mark} class="h-3.5 w-7" small={true} />}
    </span>
  );
}

export { CardFace, CardThumbnail };
