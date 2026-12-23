// What the month spent or earned under each tag.
import type { VNode } from "preact";
import { useState } from "preact/hooks";
import { Glyph } from "../../components/atoms/item-icon.tsx";
import { BreakdownRow } from "../../components/molecules/breakdown-row.tsx";
import { SegmentedToggle } from "../../components/molecules/segmented-toggle.tsx";
import { card } from "../../components/shared/classes.ts";
import { useI18n } from "../../i18n/context.ts";
import { entriesHref } from "./links.ts";
import type { Currency, TagIcons } from "./requests.ts";

type Kind = "expense" | "income";

interface Props {
  section: Currency;
  month: string;
  accountIds: readonly string[];
  tagIcons: TagIcons;
}

// The rows with something on the chosen side, largest first; the untagged one comes last.
function sides(section: Currency, kind: Kind) {
  const side = kind === "income" ? "income" : "expenses";
  const tags = section.tags
    .filter((tag) => tag[side].minorUnits > 0)
    .map((tag) => ({ tag, amount: tag[side] }))
    .sort((one, other) => other.amount.minorUnits - one.amount.minorUnits);
  const untagged = section.untagged[side];
  const largest = Math.max(untagged.minorUnits, ...tags.map(({ amount }) => amount.minorUnits));
  return { tags, untagged, largest };
}

function Rows({ section, month, accountIds, tagIcons, kind }: Props & { kind: Kind }): VNode {
  const { t } = useI18n();
  const { tags, untagged, largest } = sides(section, kind);
  return (
    <ul class="flex flex-col gap-3">
      {tags.map(({ tag, amount }) => (
        <li key={tag.id}>
          <BreakdownRow
            label={tag.name}
            mark={<Glyph kind="tag" icon={tagIcons.get(tag.id)} class="size-4" />}
            note={tag.archived ? t("month.tag_archived") : undefined}
            amount={amount}
            share={amount.minorUnits / largest}
            href={entriesHref(month, { kind, tagId: tag.id, accountIds })}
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
      {section.tagsOverlap ? (
        <p class="text-label text-text-secondary">{t("month.tags_overlap")}</p>
      ) : null}
    </section>
  );
}

export { ByTag };
