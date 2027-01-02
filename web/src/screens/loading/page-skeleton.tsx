// A page that is still being fetched: its heading and the skeleton it shows while it reads.
import type { VNode } from "preact";
import { useLocation } from "preact-iso";
import { LoadingRegion, SkeletonRow } from "../../components/atoms/skeleton.tsx";
import { MonthSwitcher } from "../../components/organisms/month-switcher.tsx";
import { pageFrame, pageTitle } from "../../components/shared/classes.ts";
import type { Section } from "../../components/shared/navigation.ts";
import { useI18n } from "../../i18n/context.ts";
import { monthAsked, monthHref } from "../month/links.ts";
import {
  AccountsSkeletons,
  CardsSkeletons,
  EntriesSkeletons,
  ItemsSkeletons,
  MonthSkeletons,
} from "./skeletons.tsx";

// The month switcher works before the page arrives: it only moves the address.
function Month(): VNode {
  const { query, route } = useLocation();
  return (
    <>
      <MonthSwitcher
        month={monthAsked(query.month)}
        onChange={(chosen): void => route(monthHref(chosen))}
      />
      <MonthSkeletons />
    </>
  );
}

function SettingsSkeletons(): VNode {
  return (
    <div class="w-full max-w-105">
      <LoadingRegion>
        <SkeletonRow />
        <SkeletonRow />
        <SkeletonRow />
      </LoadingRegion>
    </div>
  );
}

const skeletons: Readonly<Record<Section, () => VNode>> = {
  month: Month,
  entries: EntriesSkeletons,
  accounts: AccountsSkeletons,
  cards: CardsSkeletons,
  organize: ItemsSkeletons,
  settings: SettingsSkeletons,
};

function PageSkeleton({ section }: { section: Section }): VNode {
  const { t } = useI18n();
  const Content = skeletons[section];
  return (
    <div class={pageFrame}>
      <h1 class={section === "month" ? "sr-only" : pageTitle}>{t(`nav.${section}`)}</h1>
      <Content />
    </div>
  );
}

export { PageSkeleton };
