// The Figma `Item icon` and `Glyph/*`: the chosen icon of an item, or the default of its kind, in
// its color. A brand logo keeps its own colors. Decorative: the name is always written beside it.
import type { VNode } from "preact";
import { type ColorKey, tintOf } from "../shared/color-catalogue.ts";
import {
  brandFile,
  glyphs,
  type IconKey,
  type ItemKind,
  isBrand,
  kinds,
} from "../shared/icon-catalogue.ts";

interface Props {
  kind: ItemKind;
  icon?: IconKey | null | undefined;
  color?: ColorKey | null | undefined;
  class?: string;
}

// A server newer than this build may know a key this build does not.
function known({ kind, icon }: Props): IconKey {
  const held = icon !== null && icon !== undefined && (isBrand(icon) || icon in glyphs);
  return held ? icon : kinds[kind].fallback;
}

// The bare drawing, as on a tag chip or a breakdown row.
function Glyph(props: Props): VNode {
  const { class: extra = "size-5" } = props;
  const key = known(props);
  if (isBrand(key)) {
    return (
      <img
        aria-hidden="true"
        data-icon={key}
        class={`shrink-0 rounded-sm ${extra}`}
        width="40"
        height="40"
        src={`/brands/${brandFile(key)}`}
        alt=""
      />
    );
  }
  const Drawing = glyphs[key];
  const ink = tintOf(props.color)?.ink ?? "";
  return <Drawing aria-hidden="true" data-icon={key} class={`shrink-0 ${extra} ${ink}`} />;
}

const tiles = {
  // 40px, the 30px one of a wide row, and the 20 and 16px ones beside a written name.
  card: { tile: "size-10 rounded-md", glyph: "size-5" },
  row: { tile: "size-10 rounded-md lg:size-7.5", glyph: "size-5 lg:size-4" },
  cell: { tile: "size-5 rounded-sm", glyph: "size-3.5" },
  inline: { tile: "size-4 rounded-sm", glyph: "size-3" },
} as const;

interface TileProps extends Props {
  size?: keyof typeof tiles;
  faded?: boolean;
  // On a subtle surface, where the usual tile would vanish.
  raised?: boolean;
}

// The drawing on its tile.
function ItemIcon(all: TileProps): VNode {
  const { size = "card", faded = false, raised = false, color, ...props } = all;
  const brand = isBrand(known(props));
  const { tile, glyph } = tiles[size];
  const tint = brand ? undefined : tintOf(color);
  const plain = `text-text-primary ${raised ? "bg-bg-surface" : "bg-bg-subtle"}`;
  const fill = tint ? `${tint.fill} ${tint.ink}` : plain;
  return (
    <span
      aria-hidden="true"
      class={`inline-flex shrink-0 items-center justify-center overflow-hidden ${tile} ${brand ? "border border-border-default" : fill} ${faded ? "opacity-60" : ""}`}
    >
      <Glyph {...props} class={brand ? "size-full" : glyph} />
    </span>
  );
}

export { Glyph, ItemIcon };
