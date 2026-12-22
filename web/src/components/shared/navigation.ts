import type { IconName } from "../atoms/icon-paths.ts";

type Section = "month" | "entries" | "accounts";

// The signed-in sections, in the order both bars show them.
const sections: readonly { key: Section; icon: IconName }[] = [
  { key: "month", icon: "month" },
  { key: "entries", icon: "list" },
  { key: "accounts", icon: "bank" },
];

interface NavigationProps {
  current: Section;
  hrefs: Readonly<Record<Section, string>>;
  onAdd: () => void;
}

export type { NavigationProps, Section };
export { sections };
