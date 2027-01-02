// What a tooltip says of a limit that a card face shortens.
import { useI18n } from "../../i18n/context.ts";
import { formatMoney, type Money, shortened } from "../../i18n/money.ts";

function useFullLimit(limit: Money | undefined): string | undefined {
  const { locale, t } = useI18n();
  return limit === undefined || !shortened(limit)
    ? undefined
    : t("cards.limit_full", { amount: formatMoney(limit, locale) });
}

export { useFullLimit };
