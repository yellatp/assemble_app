import { readFileSync, existsSync, statSync, readdirSync } from "node:fs";
import { join, resolve, relative, posix } from "node:path";
import { parse } from "yaml";
import { diagnostic, type PackDiagnostic } from "./diagnostics.ts";

export function readYamlFile(file: string): { value: unknown; diagnostics: PackDiagnostic[] } {
  try {
    const text = readFileSync(file, "utf8");
    return { value: parse(text), diagnostics: [] };
  } catch (error) {
    return {
      value: undefined,
      diagnostics: [
        diagnostic("YAML_PARSE_ERROR", error instanceof Error ? error.message : String(error), {
          file,
        }),
      ],
    };
  }
}

export function isSafeRelativePath(value: string): boolean {
  if (!value) return false;
  if (value.startsWith("/") || value.startsWith("\\")) return false;
  if (/^[A-Za-z]:/.test(value)) return false;
  const normalized = value.replace(/\\/g, "/");
  const parts = normalized.split("/").filter((p) => p.length > 0);
  if (parts.length === 0) return false;
  if (parts.some((p) => p === ".." || p === ".")) return false;
  return true;
}

export function resolveSafePath(
  baseDir: string,
  rel: string,
  file: string,
  path: string,
): string | PackDiagnostic {
  if (!isSafeRelativePath(rel)) {
    return diagnostic("UNSAFE_PATH", `Unsafe path: ${rel}`, { file, path });
  }
  const full = resolve(baseDir, rel.replace(/\//g, posix.sep));
  const relToBase = relative(resolve(baseDir), full);
  if (relToBase.startsWith("..") || /^[A-Za-z]:/.test(relToBase)) {
    return diagnostic("UNSAFE_PATH", `Path escapes base directory: ${rel}`, { file, path });
  }
  return full;
}

export function assertFileExists(
  full: string,
  rel: string,
  file: string,
  path: string,
): PackDiagnostic | null {
  if (!existsSync(full) || !statSync(full).isFile()) {
    return diagnostic("FILE_MISSING", `Missing referenced file: ${rel}`, { file, path });
  }
  return null;
}

export function assertDirExists(
  full: string,
  rel: string,
  file: string,
  path: string,
): PackDiagnostic | null {
  if (!existsSync(full) || !statSync(full).isDirectory()) {
    return diagnostic("FILE_MISSING", `Missing referenced directory: ${rel}`, { file, path });
  }
  return null;
}

export function walkFiles(dir: string): string[] {
  const out: string[] = [];
  for (const entry of readdirSync(dir, { withFileTypes: true })) {
    const full = join(dir, entry.name);
    if (entry.isDirectory()) out.push(...walkFiles(full));
    else if (entry.isFile()) out.push(full);
  }
  return out;
}

export function collectNamedFiles(root: string, name: string): string[] {
  const out: string[] = [];
  const walk = (dir: string) => {
    for (const entry of readdirSync(dir, { withFileTypes: true })) {
      const full = join(dir, entry.name);
      if (entry.isDirectory()) walk(full);
      else if (entry.isFile() && entry.name === name) out.push(full);
    }
  };
  if (existsSync(root)) walk(root);
  return out.sort();
}
