import type { VNode } from "preact";
import { useState } from "preact/hooks";
import { Glyph } from "../components/atoms/item-icon.tsx";
import { AccountCard } from "../components/molecules/account-card.tsx";
import { BreakdownRow } from "../components/molecules/breakdown-row.tsx";
import { LinkTabs } from "../components/molecules/link-tabs.tsx";
import { StatCard } from "../components/molecules/stat-card.tsx";
import { TopBar } from "../components/molecules/top-bar.tsx";
import { BottomBar } from "../components/organisms/bottom-bar.tsx";
import { EntryRow } from "../components/organisms/entry-row.tsx";
import { ItemRow } from "../components/organisms/item-row.tsx";
import { MonthSwitcher } from "../components/organisms/month-switcher.tsx";
import { Sidebar } from "../components/organisms/sidebar.tsx";
import { TableHeader } from "../components/organisms/table-header.tsx";
import { UserMenu, UserMenuButton } from "../components/organisms/user-menu.tsx";
import type { Entry } from "../components/types.ts";

const nothing = (): undefined => undefined;
const email = "ana@example.com";
const actions = [
  { label: "Rename", onSelect: nothing },
  { label: "Archive", onSelect: nothing },
];
const hrefs = {
  month: "#month",
  entries: "#entries",
  accounts: "#accounts",
  cards: "#cards",
  organize: "#organize",
  settings: "#settings",
};
const brl = (minorUnits: number) => ({ minorUnits, currency: "BRL" });
const expense: Entry = {
  kind: "expense",
  date: "2026-12-22",
  name: "Pão de Açúcar",
  account: "Nubank",
  accountIcon: "brand-nubank",
  icon: "supermarket",
  tags: [{ name: "mercado", icon: "supermarket" }],
  amount: brl(18_240),
};
const entries: Entry[] = [
  expense,
  { ...expense, kind: "income", name: "Empresa Ltda", icon: "company", amount: brl(850_000) },
  { ...expense, date: "2026-12-20", voided: true },
];
const shares = [1, 0.75, 0.5, 0.25, 0.12];

function Data(): VNode {
  return (
    <>
      <div class="grid items-start gap-4 md:grid-cols-3">
        <StatCard kind="income" amount={brl(850_000)} href="#income" />
        <StatCard kind="expenses" amount={brl(513_290)} href="#expenses" />
        <StatCard kind="balance" amount={brl(336_710)} />
        <AccountCard
          name="Conta corrente"
          institution="Nubank"
          icon="brand-nubank"
          balance={brl(421_075)}
          actions={actions}
        />
        <AccountCard
          name="Poupança"
          institution="Nubank"
          icon="brand-nubank"
          balance={brl(421_075)}
          actions={actions}
          archived={true}
        />
      </div>
      <div class="max-w-105">
        {shares.map((share) => (
          <BreakdownRow
            key={share}
            mark={<Glyph kind="tag" class="size-4" />}
            label="mercado"
            amount={brl(124_030)}
            share={share}
            href="#tag"
          />
        ))}
      </div>
      <div>
        <TableHeader />
        <ul>
          {entries.map((entry) => (
            <EntryRow key={`${entry.name}-${entry.date}`} entry={entry} actions={actions} />
          ))}
        </ul>
      </div>
    </>
  );
}

function Managed(): VNode {
  return (
    <>
      <LinkTabs label="Organize" tabs={[{ href: "#tags", label: "Tags" }]} current="#tags" />
      <ItemRow
        kind="tag"
        name="mercado"
        icon="supermarket"
        color="teal"
        archived={false}
        actions={actions}
      />
      <ItemRow
        kind="tag"
        name="reforma"
        icon="repairs"
        color={null}
        archived={true}
        actions={actions}
      />
    </>
  );
}

function Navigation(): VNode {
  const [month, setMonth] = useState("2026-12");
  return (
    <>
      <TopBar title="Month">
        <UserMenuButton place="top-bar" email={email} onSignOut={nothing} />
      </TopBar>
      <BottomBar current="month" hrefs={hrefs} onAdd={nothing} />
      <div class="hidden h-100 md:flex">
        <Sidebar current="entries" hrefs={hrefs} onAdd={nothing}>
          <UserMenuButton place="sidebar" email={email} onSignOut={nothing} />
        </Sidebar>
      </div>
      <UserMenu email={email} organizeHref="#organize" onSignOut={nothing} signOutFailed={true} />
      <MonthSwitcher month={month} onChange={setMonth} />
    </>
  );
}

export { Data, Managed, Navigation };
