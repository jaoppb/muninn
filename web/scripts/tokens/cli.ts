import process from "node:process";
import { checkTokens, repositoryFiles, writeTokens } from "./files.ts";

const [, , command] = process.argv;

if (command === "write") {
  writeTokens(repositoryFiles);
} else if (command === "check") {
  const differences = checkTokens(repositoryFiles);
  if (differences.length > 0) {
    process.stderr.write(
      `${differences.join("\n")}\nRun 'just web-tokens', or re-export the Figma variables.\n`,
    );
    process.exitCode = 1;
  }
} else {
  process.stderr.write("usage: cli.ts write|check\n");
  process.exitCode = 2;
}
