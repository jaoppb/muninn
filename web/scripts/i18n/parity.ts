// Two catalogs agree on their keys, the kind of each message and its parameters.
import type { Catalog, Message } from "../../src/i18n/message.ts";

function texts(message: Message): string[] {
  return typeof message === "string" ? [message] : Object.values(message);
}

function parameters(message: Message): string {
  const names = texts(message).flatMap((text) => text.match(/\{\w+\}/gu) ?? []);
  return [...new Set(names)].sort().join(" ");
}

function difference(key: string, en: Message | undefined, ptBr: Message | undefined): string[] {
  if (en === undefined || ptBr === undefined) {
    return [`${key}: missing in ${en === undefined ? "en" : "pt-BR"}`];
  }
  if (typeof en !== typeof ptBr) {
    return [`${key}: plural in one language only`];
  }
  return parameters(en) === parameters(ptBr) ? [] : [`${key}: parameters differ`];
}

function parityProblems(en: Catalog, ptBr: Catalog): string[] {
  const keys = new Set([...Object.keys(en), ...Object.keys(ptBr)]);
  return [...keys].flatMap((key) => difference(key, en[key], ptBr[key]));
}

export { parityProblems };
