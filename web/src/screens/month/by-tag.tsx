// What the month spent or earned under each tag.
import type { VNode } from "preact";
import { useState } from "preact/hooks";
import { Glyph } from "../../components/atoms/item-icon.tsx";
import { BreakdownRow } from "../../components/molecules/breakdown-row.tsx";
import { SegmentedToggle } from "../../components/molecules/segmented-toggle.tsx";
import { card } from "../../components/shared/classes.ts";
import { useI18n } from "../../i18n/context.ts";
import { entriesHref } from "./links.ts";
import type { Currency, Reading } from "./requests.ts";

type Kind = "expense" | "income";

interface Props {
  section: Currency;
  month: string;
  accountIds: readonly string[];
  reading: Reading;
}

// What left the accounts has one amount per tag, of expenses only.
function sidesLeft(section: Currency) {
  const { tags, untagged: rest } = section.leftAccounts.byTag;
  const rows = tags
    .filter((row) => row.amount.minorUnits > 0)
    .sort((one, other) => other.amount.minorUnits - one.amount.minorUnits);
  const largest = Math.max(rest.minorUnits, ...rows.map(({ amount }) => amount.minorUnits));
  return { tags: rows, untagged: rest, largest };
}

// The rows with something on the chosen side, largest first; the untagged one comes last.
function sides(section: Currency, kind: Kind) {
  const side = kind === "income" ? "income" : "expenses";
  const tags = section.byTag.tags
    .filter((row) => row.totals[side].minorUnits > 0)
    .map(({ tag, totals }) => ({ tag, amount: totals[side] }))
    .sort((one, other) => other.amount.minorUnits - one.amount.minorUnits);
  const untagged = section.byTag.untagged[side];
  const largest = Math.max(untagged.minorUnits, ...tags.map(({ amount }) => amount.minorUnits));
  return { tags, untagged, largest };
}

function Rows({ section, month, accountIds, kind, reading }: Props & { kind: Kind }): VNode {
  const { t } = useI18n();
  const left = reading === "left" && kind === "expense";
  const { tags, untagged, largest } = left ? sidesLeft(section) : sides(section, kind);
  return (
    <ul class="flex flex-col gap-3">
      {tags.map(({ tag, amount }) => (
        <li key={tag.id}>
          <BreakdownRow
            label={tag.name}
            mark={<Glyph kind="tag" icon={tag.look.icon} color={tag.look.color} class="size-4" />}
            note={tag.archivedAt === null ? undefined : t("month.tag_archived")}
            amount={amount}
            share={amount.minorUnits / largest}
            // The entries list reads by purchase date: it would not add up to this.
            {...(left ? {} : { href: entriesHref(month, { kind, tagId: tag.id, accountIds }) })}
          />
        </li>
      ))}
      {untagged.minorUnits > 0 ? (
        <li>
          <BreakdownRow
            label={t("month.untagged")}
            amount={untagged}
            share={untagged.minorUnits / largest}
          />
        </li>
      ) : null}
    </ul>
  );
}

function ByTag(props: Props & { heading: "h2" | "h3" }): VNode {
  const { t } = useI18n();
  const [kind, setKind] = useState<Kind>("expense");
  const { heading: Heading, section } = props;
  return (
    <section class={`${card} flex flex-col gap-3 bg-bg-surface`}>
      <Heading class="text-title text-text-primary">{t("month.by_tag")}</Heading>
      <SegmentedToggle
        label={t("month.shown_kind")}
        hideLabel={true}
        options={[
          { value: "expense", label: t("entry.expense") },
          { value: "income", label: t("entry.income") },
        ]}
        value={kind}
        onChange={setKind}
      />
      <Rows {...props} kind={kind} />
      {section.byTag.overlap ? (
        <p class="text-label text-text-secondary">{t("month.tags_overlap")}</p>
      ) : null}
    </section>
  );
}

export { ByTag };
