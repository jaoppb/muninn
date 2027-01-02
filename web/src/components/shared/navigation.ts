import type { IconName } from "../atoms/icon-paths.ts";

type Section = "month" | "entries" | "accounts" | "cards" | "organize" | "settings";

// The signed-in sections, in the order both bars show them.
// `wideOnly` sections are reached from the user menu below 768px.
const sections: readonly { key: Section; icon: IconName; wideOnly?: boolean }[] = [
  { key: "month", icon: "month" },
  { key: "entries", icon: "list" },
  { key: "accounts", icon: "bank" },
  { key: "cards", icon: "card" },
  { key: "organize", icon: "tag", wideOnly: true },
  { key: "settings", icon: "settings", wideOnly: true },
];

interface NavigationProps {
  current: Section;
  hrefs: Readonly<Record<Section, string>>;
  onAdd: () => void;
}

export type { NavigationProps, Section };
export { sections };
