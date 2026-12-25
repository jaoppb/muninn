// The four things a refund can do to the installments, as the card and the refund dialogs ask it.
import type { VNode } from "preact";
import { RadioGroup } from "../../components/molecules/radio-group.tsx";
import { useI18n } from "../../i18n/context.ts";
import type { Rule } from "./requests.ts";

const rules: readonly Rule[] = ["credit", "cancel_last", "cancel_next", "spread"];

interface Props {
  label: string;
  value: Rule;
  onChange: (rule: Rule) => void;
  disabled?: boolean | undefined;
}

function RuleField(props: Props): VNode {
  const { t } = useI18n();
  const options = rules.map((rule) => ({
    value: rule,
    label: t(`refunds.rule_${rule}`),
    note: t(`refunds.rule_${rule}_note`),
  }));
  return <RadioGroup {...props} options={options} />;
}

export { RuleField };
