// The report answers an account's own icon and color only: without one, it is drawn with its
// bank's.
import { type Account, shownColor, shownIcon } from "../accounts/requests.ts";
import type { Month } from "./requests.ts";

function withBankIcons(report: Month, accounts: readonly Account[]): Month {
  const drawn = new Map(
    accounts.map((account) => [
      account.id,
      { icon: shownIcon(account), color: shownColor(account) },
    ]),
  );
  const currencies = report.currencies.map((section) => ({
    ...section,
    accounts: section.accounts.map((row) => ({
      ...row,
      account: { ...row.account, look: drawn.get(row.account.id) ?? row.account.look },
    })),
  }));
  return { ...report, currencies };
}

export { withBankIcons };
