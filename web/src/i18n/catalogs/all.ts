import type { Locale } from "../locale.ts";
import type { Translation } from "../message.ts";
import { en } from "./en.ts";
import { ptBr } from "./pt-br.ts";

type MessageKey = keyof typeof en;

const catalogs: Readonly<Record<Locale, Translation<typeof en>>> = { en, "pt-BR": ptBr };

export { catalogs, type MessageKey };
