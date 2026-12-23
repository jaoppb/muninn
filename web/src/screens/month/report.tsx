// A month with entries: the totals of every currency, then what explains each.
import type { VNode } from "preact";
import { useI18n } from "../../i18n/context.ts";
import { ByAccount } from "./by-account.tsx";
import { ByTag } from "./by-tag.tsx";
import type { Currency, Month, TagIcons } from "./requests.ts";
import { Totals } from "./totals.tsx";

interface Props {
  section: Currency;
  month: string;
  // Whether the month has more than this currency.
  several: boolean;
  tagIcons: TagIcons;
}

// The entries have no currency filter: its accounts stand for it.
function narrowing({ section, several }: Props): readonly string[] {
  return several ? section.accounts.map((account) => account.id) : [];
}

function CurrencyName({ section }: { section: Currency }): VNode {
  const { t } = useI18n();
  return (
    <h2 class="text-label text-text-secondary">
      {t("month.totals_in", { currency: section.currency })}
    </h2>
  );
}

function Breakdowns(props: Props): VNode {
  const { section, month, several } = props;
  const heading = several ? "h3" : "h2";
  return (
    <>
      {several ? <CurrencyName section={section} /> : null}
      <div class="grid items-start gap-3 xl:grid-cols-[26.25rem_minmax(0,1fr)]">
        <ByTag
          section={section}
          month={month}
          accountIds={narrowing(props)}
          tagIcons={props.tagIcons}
          heading={heading}
        />
        <ByAccount accounts={section.accounts} month={month} heading={heading} />
      </div>
    </>
  );
}

function Report({ report, tagIcons }: { report: Month; tagIcons: TagIcons }): VNode {
  const { month, currencies } = report;
  const several = currencies.length > 1;
  const sections = currencies.map((section) => ({ section, month, several, tagIcons }));
  return (
    <>
      {sections.map((props) => (
        <div key={`totals-${props.section.currency}`} class="flex flex-col gap-3">
          {several ? <CurrencyName section={props.section} /> : null}
          <Totals section={props.section} month={month} accountIds={narrowing(props)} />
        </div>
      ))}
      {sections.map((props) => (
        <div key={`breakdowns-${props.section.currency}`} class="flex flex-col gap-3">
          <Breakdowns {...props} />
        </div>
      ))}
    </>
  );
}

export { Report };
