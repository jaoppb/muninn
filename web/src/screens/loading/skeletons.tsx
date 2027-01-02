// The skeleton of each page's content: shown while its data is read, and while the page itself is
// fetched, so they live outside the page modules.
import type { VNode } from "preact";
import { LoadingRegion, SkeletonCard, SkeletonRow } from "../../components/atoms/skeleton.tsx";
import { accountsGrid, card } from "../../components/shared/classes.ts";
import { columns } from "../cards/layout.ts";

// As many as the frames draw: three monthRows below 768px, two columns of four from there up.
const monthRows = ["1", "2", "3", "4"];
const monthNarrowRows = 3;

function MonthRows({ class: extra }: { class: string }): VNode {
  return (
    <div class={`${card} flex-col gap-3 bg-bg-surface ${extra}`}>
      {monthRows.map((row, index) => (
        <div key={row} class={index < monthNarrowRows ? "" : "hidden md:block"}>
          <SkeletonRow />
        </div>
      ))}
    </div>
  );
}

function MonthSkeletons(): VNode {
  return (
    <LoadingRegion>
      <div class="grid gap-3 lg:grid-cols-3">
        <SkeletonCard />
        <SkeletonCard />
        <SkeletonCard />
      </div>
      <div class="grid gap-3 lg:grid-cols-3">
        <MonthRows class="flex" />
        <MonthRows class="hidden md:flex" />
        <MonthRows class="hidden md:flex" />
      </div>
      <div class="h-11 w-58 rounded-md bg-bg-subtle motion-safe:animate-pulse" />
      <div class="grid gap-3 lg:grid-cols-3">
        <MonthRows class="flex" />
        <MonthRows class="hidden md:flex" />
        <MonthRows class="hidden md:flex" />
      </div>
      <div class="grid gap-3 md:grid-cols-2">
        <MonthRows class="flex" />
        <MonthRows class="hidden md:flex" />
      </div>
    </LoadingRegion>
  );
}

const cardsLeftRows = ["1", "2"];
const cardsRightRows = ["1", "2", "3", "4", "5"];
// A narrow page is drawn with four.
const cardsNarrowRows = 4;

function CardsSkeletons(): VNode {
  return (
    <LoadingRegion>
      <div class={`${columns} gap-6`}>
        <div class="flex flex-col gap-3">
          <SkeletonCard />
          {cardsLeftRows.map((row) => (
            <div key={row} class="hidden lg:block">
              <SkeletonRow />
            </div>
          ))}
        </div>
        <div class="flex flex-col gap-3">
          <SkeletonCard />
          {cardsRightRows.map((row, index) => (
            <div key={row} class={index < cardsNarrowRows ? "" : "hidden lg:block"}>
              <SkeletonRow />
            </div>
          ))}
        </div>
      </div>
    </LoadingRegion>
  );
}

// As many as the frames draw: seven from 768px up, six below.
const entriesBones = ["1", "2", "3", "4", "5", "6", "7"];
const entriesNarrowBones = 6;

function EntriesSkeletons(): VNode {
  return (
    <LoadingRegion>
      {entriesBones.map((bone, index) => (
        <div key={bone} class={index < entriesNarrowBones ? "" : "hidden md:block"}>
          <SkeletonRow />
        </div>
      ))}
    </LoadingRegion>
  );
}

// As many as the frames draw: six from 768px up, four below.
const accountsBones = ["1", "2", "3", "4", "5", "6"];
const accountsNarrowBones = 4;

function AccountsSkeletons(): VNode {
  return (
    <LoadingRegion>
      <div class={accountsGrid}>
        {accountsBones.map((bone, index) => (
          <div key={bone} class={index < accountsNarrowBones ? "" : "hidden md:block"}>
            <SkeletonCard />
          </div>
        ))}
      </div>
    </LoadingRegion>
  );
}

// As many as the frames draw: six from 768px up, five below.
const itemsBones = ["1", "2", "3", "4", "5", "6"];
const itemsNarrowBones = 5;

function ItemsSkeletons(): VNode {
  return (
    <LoadingRegion>
      {itemsBones.map((bone, index) => (
        <div key={bone} class={index < itemsNarrowBones ? "" : "hidden md:block"}>
          <SkeletonRow />
        </div>
      ))}
    </LoadingRegion>
  );
}

export { AccountsSkeletons, CardsSkeletons, EntriesSkeletons, ItemsSkeletons, MonthSkeletons };
