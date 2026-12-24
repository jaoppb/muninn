// The report answers an account's own icon only: without one, it is drawn with its bank's.
import { type Account, shownIcon } from "../accounts/requests.ts";
import type { Month } from "./requests.ts";

function withBankIcons(report: Month, accounts: readonly Account[]): Month {
  const drawn = new Map(accounts.map((account) => [account.id, shownIcon(account)]));
  const currencies = report.currencies.map((section) => ({
    ...section,
    accounts: section.accounts.map((row) => ({ ...row, icon: drawn.get(row.id) ?? row.icon })),
  }));
  return { ...report, currencies };
}

export { withBankIcons };
