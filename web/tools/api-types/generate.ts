import { readFile, writeFile } from "node:fs/promises";
import process from "node:process";
import openapiTypescript, {
  astToString,
  COMMENT_HEADER,
  type SchemaObject,
} from "openapi-typescript";
import ts from "typescript";

// openapi-typescript does not read `x-extensible-enum`, which lists the error codes (ADR 0011):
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

const [, , input, output] = process.argv;
if (input === undefined || output === undefined) {
  process.stderr.write("usage: generate.ts <openapi.json> <output.d.ts>\n");
  process.exitCode = 2;
} else {
  const document = JSON.parse(await readFile(input, "utf8"));
  const nodes = await openapiTypescript(document, { transform: extensibleEnum });
  await writeFile(output, `${COMMENT_HEADER}${astToString(nodes)}`);
}
