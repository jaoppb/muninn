// The never-translated terms of docs/glossary.md keep their spelling in every message.
import type { Catalog, Message } from "../../src/i18n/message.ts";

interface Found {
  valid: number;
  altered: string[];
}

const heading = "## Terms that are never translated";
const sentenceEnd = /[.!?:]\s+$/u;

function glossaryTerms(markdown: string): string[] {
  const section = markdown.split(heading)[1]?.split("\n## ")[0] ?? "";
  const rows = section.split("\n").filter((line) => line.startsWith("|"));
  // The first two rows are the table header and its rule.
  return rows.slice(2).map((row) => row.split("|")[1]?.trim() ?? "");
}

function capitalised(term: string): string {
  return `${term.charAt(0).toUpperCase()}${term.slice(1)}`;
}

// A lowercase term takes a capital only where a sentence or a label starts.
function isExact(word: string, term: string, before: string): boolean {
  const startsSentence = before.trim() === "" || sentenceEnd.test(before);
  return word === term || (startsSentence && word === capitalised(term));
}

function find(text: string, term: string): Found {
  const pattern = new RegExp(`(?<![\\p{L}\\p{N}_])(${term})s?(?![\\p{L}\\p{N}_])`, "giu");
  const found: Found = { valid: 0, altered: [] };
  for (const match of text.matchAll(pattern)) {
    const [whole, word = ""] = match;
    const plural = whole.slice(word.length);
    if (plural !== "S" && isExact(word, term, text.slice(0, match.index))) {
      found.valid += 1;
    } else {
      found.altered.push(whole);
    }
  }
  return found;
}

function form(message: Message, name: string): string {
  if (typeof message === "string") {
    return message;
  }
  return new Map(Object.entries(message)).get(name) ?? message.other;
}

function formNames(...messages: Message[]): string[] {
  const names = messages.flatMap((message) =>
    typeof message === "string" ? ["other"] : Object.keys(message),
  );
  return [...new Set(names)];
}

function termProblems(key: string, term: string, pair: [string, string]): string[] {
  const [en, ptBr] = pair.map((text) => find(text, term)) as [Found, Found];
  const altered = [...en.altered, ...ptBr.altered].map(
    (word) => `${key}: "${word}" alters ${term}`,
  );
  if (altered.length > 0 || en.valid === ptBr.valid) {
    return altered;
  }
  return [`${key}: ${term} appears ${en.valid} times in en and ${ptBr.valid} in pt-BR`];
}

function keyProblems(key: string, terms: string[], pair: [Message, Message]): string[] {
  const [en, ptBr] = pair;
  const problems = formNames(en, ptBr).flatMap((name) =>
    terms.flatMap((term) => termProblems(key, term, [form(en, name), form(ptBr, name)])),
  );
  return [...new Set(problems)];
}

// Keys missing from a language are reported by the parity check.
function glossaryProblems(terms: string[], en: Catalog, ptBr: Catalog): string[] {
  return Object.entries(en).flatMap(([key, message]) => {
    const other = ptBr[key];
    return other === undefined ? [] : keyProblems(key, terms, [message, other]);
  });
}

export { glossaryProblems, glossaryTerms };
