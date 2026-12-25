// The blocks of a month read by what was spent or by what left the accounts, and its transfers.
import type { ComponentChildren, VNode } from "preact";
import { Icon } from "../../components/atoms/icon.tsx";
import { ItemIcon } from "../../components/atoms/item-icon.tsx";
import { PaymentIcon } from "../../components/atoms/payment-icon.tsx";
import { BreakdownRow } from "../../components/molecules/breakdown-row.tsx";
import { SegmentedToggle } from "../../components/molecules/segmented-toggle.tsx";
import { card } from "../../components/shared/classes.ts";
import { useI18n } from "../../i18n/context.ts";
import { formatDayMonth } from "../../i18n/date.ts";
import { formatMoney } from "../../i18n/money.ts";
import { shownColor, shownIcon } from "../accounts/requests.ts";
import type { Currency, Reading } from "./requests.ts";

interface Props {
  section: Currency;
  reading: Reading;
  onChange: (reading: Reading) => void;
  heading: "h2" | "h3";
}

type Heading = Props["heading"];

function Block(props: { heading: Heading; title: string; children: ComponentChildren }): VNode {
  const { heading: Title, title, children } = props;
  return (
    <section class={`${card} flex flex-col gap-3 bg-bg-surface`}>
      <Title class="text-title text-text-primary">{title}</Title>
      {children}
    </section>
  );
}

const largestOf = (rows: readonly { amount: { minorUnits: number } }[]): number =>
  Math.max(1, ...rows.map(({ amount }) => amount.minorUnits));

function ByCard({ rows, heading }: { rows: Currency["byCard"]; heading: Heading }): VNode | null {
  const { t } = useI18n();
  const largest = largestOf(rows);
  return rows.length === 0 ? null : (
    <Block heading={heading} title={t("month.by_card")}>
      <ul class="flex flex-col gap-3">
        {rows.map(({ card: paid, amount }) => (
          <li key={paid.id}>
            <BreakdownRow
              label={paid.name}
              mark={
                <ItemIcon
                  kind="card"
                  icon={shownIcon(paid)}
                  color={shownColor(paid)}
                  size="inline"
                />
              }
              amount={amount}
              share={amount.minorUnits / largest}
            />
          </li>
        ))}
      </ul>
    </Block>
  );
}

function ByMethod({ rows, heading }: { rows: Currency["byMethod"]; heading: Heading }) {
  const { t } = useI18n();
  const largest = largestOf(rows);
  return rows.length === 0 ? null : (
    <Block heading={heading} title={t("month.by_method")}>
      <ul class="flex flex-col gap-3">
        {rows.map(({ method, amount }) => (
          <li key={method ?? "none"}>
            <BreakdownRow
              label={t(`method.${method ?? "none"}`)}
              mark={method === null ? undefined : <PaymentIcon method={method} />}
              amount={amount}
              share={amount.minorUnits / largest}
            />
          </li>
        ))}
      </ul>
    </Block>
  );
}

// Money between the person's own accounts: in neither reading.
function Transfers({ section, heading }: { section: Currency; heading: Heading }): VNode | null {
  const { locale, t } = useI18n();
  const { transfers } = section;
  return transfers.length === 0 ? null : (
    <Block heading={heading} title={t("month.transfers")}>
      <ul class="flex flex-col">
        {transfers.map(({ id, date, value, source, destination }) => (
          <li
            key={id}
            class="flex items-center gap-3 border-border-default border-b py-3 last:border-b-0"
          >
            <span class="inline-flex size-10 shrink-0 items-center justify-center rounded-md bg-bg-subtle text-text-primary">
              <Icon name="transfer" />
            </span>
            <span class="flex min-w-0 flex-1 flex-col">
              <span class="text-body-strong text-text-primary">
                {t("transfers.name", { from: source.name, to: destination.name })}
              </span>
              <span class="text-label text-text-secondary">
                {`${formatDayMonth(date, locale)} · ${t("entry.transfer")}`}
              </span>
            </span>
            <span class="whitespace-nowrap text-amount tabular-nums text-text-primary">
              {formatMoney(value, locale)}
            </span>
          </li>
        ))}
      </ul>
    </Block>
  );
}

function Readings({ section, reading, onChange, heading }: Props): VNode {
  const { t } = useI18n();
  const shown = reading === "left" ? section.leftAccounts : section;
  return (
    <>
      <div class="w-84 max-w-full">
        <SegmentedToggle
          label={t("month.reading")}
          hideLabel={true}
          options={[
            { value: "spent", label: t("month.spent") },
            { value: "left", label: t("month.left") },
          ]}
          value={reading}
          onChange={onChange}
        />
      </div>
      <div class="grid items-start gap-3 lg:grid-cols-3">
        <ByCard rows={shown.byCard} heading={heading} />
        <ByMethod rows={shown.byMethod} heading={heading} />
        <Transfers section={section} heading={heading} />
      </div>
    </>
  );
}

export { Readings };
