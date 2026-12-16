#!/usr/bin/env node
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { formatDiagnostics, PackCliError } from "./diagnostics.ts";
import { publish } from "./publish.ts";
import { signCatalogFile } from "./sign.ts";
import { validatePath } from "./validate.ts";
import { verifyPath } from "./verify.ts";

export const USAGE = `Usage:
  pack-cli validate <path> [--published]
  pack-cli verify <path>
  pack-cli publish <source> <out> --base-url <url>
  pack-cli sign <catalog> --output <sig>`;

type ParsedArgs = {
  command?: string;
  positionals: string[];
  options: Record<string, string>;
  flags: Set<string>;
};

class UsageError extends Error {}

export async function main(argv = process.argv.slice(2)): Promise<number> {
  try {
    const parsed = parseArgs(argv);
    if (!parsed.command) {
      console.error(USAGE);
      return 2;
    }

    if (parsed.command === "validate") {
      requireShape(parsed, 1, [], ["--published"]);
      const diagnostics = validatePath(resolve(parsed.positionals[0]), {
        published: parsed.flags.has("--published"),
      });
      if (diagnostics.length > 0) {
        console.error(formatDiagnostics(diagnostics));
        return 1;
      }
      console.log("validate: ok");
      return 0;
    }

    if (parsed.command === "verify") {
      requireShape(parsed, 1, [], []);
      const diagnostics = await verifyPath(resolve(parsed.positionals[0]));
      if (diagnostics.length > 0) {
        console.error(formatDiagnostics(diagnostics));
        return 1;
      }
      console.log("verify: ok");
      return 0;
    }

    if (parsed.command === "publish") {
      requireShape(parsed, 2, ["--base-url"], []);
      await publish(parsed.positionals[0], parsed.positionals[1], parsed.options["--base-url"]);
      console.log("publish: ok");
      return 0;
    }

    if (parsed.command === "sign") {
      requireShape(parsed, 1, ["--output"], []);
      signCatalogFile(resolve(parsed.positionals[0]), parsed.options["--output"]);
      console.log("sign: ok");
      return 0;
    }

    console.error(`Unknown command: ${parsed.command}`);
    console.error(USAGE);
    return 2;
  } catch (error) {
    if (error instanceof UsageError) {
      console.error(error.message);
      console.error(USAGE);
      return 2;
    }
    if (error instanceof PackCliError) {
      console.error(formatDiagnostics(error.diagnostics));
      return 1;
    }
    console.error(error instanceof Error ? error.message : String(error));
    return 1;
  }
}

function parseArgs(argv: string[]): ParsedArgs {
  const valueOptions = new Set(["--base-url", "--output"]);
  const parsed: ParsedArgs = { positionals: [], options: {}, flags: new Set() };

  for (let i = 0; i < argv.length; i++) {
    const arg = argv[i];
    if (arg.startsWith("--")) {
      if (valueOptions.has(arg)) {
        const value = argv[++i];
        if (!value || value.startsWith("--")) {
          throw new UsageError(`${arg} requires a value`);
        }
        parsed.options[arg] = value;
      } else if (arg === "--published") {
        parsed.flags.add(arg);
      } else {
        throw new UsageError(`Unknown option: ${arg}`);
      }
      continue;
    }
    if (!parsed.command) parsed.command = arg;
    else parsed.positionals.push(arg);
  }
  return parsed;
}

function requireShape(
  parsed: ParsedArgs,
  positionalCount: number,
  options: string[],
  flags: string[],
): void {
  if (parsed.positionals.length !== positionalCount) {
    throw new UsageError(`Expected ${positionalCount} path argument(s)`);
  }
  for (const option of options) {
    if (!(option in parsed.options)) throw new UsageError(`Missing option: ${option}`);
  }
  for (const option of Object.keys(parsed.options)) {
    if (!options.includes(option)) throw new UsageError(`Unexpected option: ${option}`);
  }
  for (const flag of parsed.flags) {
    if (!flags.includes(flag)) throw new UsageError(`Unexpected flag: ${flag}`);
  }
}

const entry = process.argv[1];
if (entry && import.meta.url === pathToFileURL(resolve(entry)).href) {
  main()
    .then((code) => {
      process.exitCode = code;
    })
    .catch((error) => {
      console.error(error instanceof Error ? error.message : String(error));
      process.exitCode = 1;
    });
}
