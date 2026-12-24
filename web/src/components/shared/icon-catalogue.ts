// The drawing of every key of the icon catalogue (docs/design/icons.md). Keys are Muninn's own, so
// a rename in Lucide changes this file and never a stored key. A released key is never removed: it
// is listed in `retired`, still drawn and no longer offered.
import {
  ArrowLeftRight,
  Baby,
  Banknote,
  Bed,
  Beer,
  Bitcoin,
  BookOpen,
  Briefcase,
  Building2,
  Bus,
  Car,
  ChartLine,
  CircleDollarSign,
  Coffee,
  Coins,
  CreditCard,
  Croissant,
  Droplet,
  Dumbbell,
  Factory,
  Film,
  Flame,
  Fuel,
  Gamepad2,
  Gift,
  GraduationCap,
  Hamburger,
  HandCoins,
  Handshake,
  Heart,
  HeartHandshake,
  Hospital,
  House,
  HouseHeart,
  Landmark,
  type LucideIcon,
  Music,
  PawPrint,
  Percent,
  PiggyBank,
  Pill,
  Plane,
  Receipt,
  Repeat,
  Shirt,
  ShoppingBag,
  ShoppingCart,
  Smartphone,
  Star,
  Store,
  Tag,
  TrainFront,
  TreePalm,
  TrendingUp,
  Tv,
  University,
  User,
  Users,
  Utensils,
  Vault,
  Wallet,
  Wifi,
  Wrench,
  Zap,
} from "lucide-preact";
import type { Schemas } from "../../api/client.ts";

type IconKey = Schemas["Icon"];
type BrandKey = Extract<IconKey, `brand-${string}`>;
type GlyphKey = Exclude<IconKey, BrandKey>;
type GroupId = "money" | "places" | "people" | "general" | "brands";
type ItemKind = "account" | "card" | "place" | "source" | "tag";

const money = {
  bank: Landmark,
  wallet: Wallet,
  savings: PiggyBank,
  cash: Banknote,
  coins: Coins,
  payer: HandCoins,
  dollar: CircleDollarSign,
  card: CreditCard,
  vault: Vault,
  investment: TrendingUp,
  chart: ChartLine,
  receipt: Receipt,
  percent: Percent,
  crypto: Bitcoin,
  exchange: ArrowLeftRight,
} as const;

const places = {
  store: Store,
  supermarket: ShoppingCart,
  shopping: ShoppingBag,
  restaurant: Utensils,
  cafe: Coffee,
  bakery: Croissant,
  "fast-food": Hamburger,
  bar: Beer,
  fuel: Fuel,
  car: Car,
  bus: Bus,
  train: TrainFront,
  plane: Plane,
  home: House,
  hospital: Hospital,
  pharmacy: Pill,
  gym: Dumbbell,
  school: GraduationCap,
  hotel: Bed,
} as const;

const people = {
  person: User,
  people: Users,
  child: Baby,
  family: HouseHeart,
  work: Briefcase,
  company: Building2,
  industry: Factory,
  partner: Handshake,
  care: HeartHandshake,
  government: University,
} as const;

const general = {
  tag: Tag,
  heart: Heart,
  star: Star,
  gift: Gift,
  book: BookOpen,
  games: Gamepad2,
  music: Music,
  movies: Film,
  tv: Tv,
  phone: Smartphone,
  internet: Wifi,
  energy: Zap,
  water: Droplet,
  gas: Flame,
  repairs: Wrench,
  clothing: Shirt,
  pet: PawPrint,
  travel: TreePalm,
  recurring: Repeat,
} as const;

const glyphs: Readonly<Record<GlyphKey, LucideIcon>> = {
  ...money,
  ...places,
  ...people,
  ...general,
};

// Muninn-held logos, drawn in their own colours from `public/brands`.
const brands: readonly BrandKey[] = [
  "brand-nubank",
  "brand-itau",
  "brand-inter",
  "brand-banco-do-brasil",
  "brand-bradesco",
  "brand-caixa",
  "brand-santander",
  "brand-c6",
  "brand-btg-pactual",
  "brand-xp",
  "brand-mercado-pago",
  "brand-picpay",
  "brand-neon",
  "brand-sicoob",
  "brand-sicredi",
  "brand-banrisul",
  "brand-safra",
  "brand-pagbank",
  "brand-banco-pan",
  "brand-wise",
  "brand-flash",
  "brand-netflix",
  "brand-spotify",
  "brand-icloud",
];

const keysOf = (group: object): readonly IconKey[] => Object.keys(group) as IconKey[];

const groups: readonly { id: GroupId; keys: readonly IconKey[] }[] = [
  { id: "money", keys: keysOf(money) },
  { id: "places", keys: keysOf(places) },
  { id: "people", keys: keysOf(people) },
  { id: "general", keys: keysOf(general) },
  { id: "brands", keys: brands },
];

const kinds: Readonly<Record<ItemKind, { fallback: GlyphKey; group: GroupId }>> = {
  account: { fallback: "bank", group: "money" },
  card: { fallback: "card", group: "money" },
  place: { fallback: "store", group: "places" },
  source: { fallback: "payer", group: "people" },
  tag: { fallback: "tag", group: "general" },
};

const retired: ReadonlySet<IconKey> = new Set();

// The groups the picker offers.
function pickable(withdrawn: ReadonlySet<IconKey> = retired) {
  return groups.map(({ id, keys }) => ({ id, keys: keys.filter((key) => !withdrawn.has(key)) }));
}

function isBrand(key: IconKey): key is BrandKey {
  return (brands as readonly IconKey[]).includes(key);
}

function brandFile(key: BrandKey): string {
  return `${key.slice("brand-".length)}.svg`;
}

export type { BrandKey, GroupId, IconKey, ItemKind };
export { brandFile, brands, glyphs, isBrand, kinds, pickable };
