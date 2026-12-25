import { readFile, writeFile } from "node:fs/promises";
import process from "node:process";
import openapiTypescript, {
  astToString,
  COMMENT_HEADER,
  type SchemaObject,
} from "openapi-typescript";
import ts from "typescript";

// openapi-typescript does not read `x-extensible-enum`, which lists the error codes (ADR 0017):
// without this they would all be typed as `string`.
function extensibleEnum(schema: SchemaObject): ts.TypeNode | undefined {
  const values: unknown = Reflect.get(schema, "x-extensible-enum");
  if (!Array.isArray(values)) {
    return undefined;
  }
  return ts.factory.createUnionTypeNode(
    values.map((value) =>
      ts.factory.createLiteralTypeNode(ts.factory.createStringLiteral(String(value))),
    ),
  );
}

// openapi-typescript drops `servers`, and the web app is built without the document beside it.
function serverModule(url: string): string {
  return `// Written by \`just api-types\` from the servers entry of docs/openapi/v1.json; do not edit.
const apiBase = ${JSON.stringify(url)};

export { apiBase };
`;
}

// The server names the currencies to offer, so the web app never lists one it refuses.
function currenciesModule(codes: readonly unknown[]): string {
  const lines = codes.map((code) => `  ${JSON.stringify(code)},\n`).join("");
  return `// Written by \`just api-types\` from x-offered-currencies of docs/openapi/v1.json; do not edit.
const offeredCurrencies: readonly string[] = [
${lines}];

export { offeredCurrencies };
`;
}

const [, , input, output, server, currencies] = process.argv;
if (
  input === undefined ||
  output === undefined ||
  server === undefined ||
  currencies === undefined
) {
  process.stderr.write(
    "usage: generate.ts <openapi.json> <output.d.ts> <server.ts> <currencies.ts>\n",
  );
  process.exitCode = 2;
} else {
  const document = JSON.parse(await readFile(input, "utf8"));
  const url: unknown = document.servers?.[0]?.url;
  if (typeof url !== "string") {
    throw new Error(`${input} has no servers entry`);
  }
  const offered: unknown = document["x-offered-currencies"];
  if (!Array.isArray(offered)) {
    throw new Error(`${input} has no x-offered-currencies`);
  }
  const nodes = await openapiTypescript(document, { transform: extensibleEnum });
  await writeFile(output, `${COMMENT_HEADER}${astToString(nodes)}`);
  await writeFile(server, serverModule(url));
  await writeFile(currencies, currenciesModule(offered));
}
