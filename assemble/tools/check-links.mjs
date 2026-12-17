// Fails when a Markdown file links to a relative document that does not exist.
import { existsSync, readFileSync, readdirSync } from "node:fs";
import { dirname, join, normalize, relative, resolve } from "node:path";

const repoRoot = resolve(import.meta.dirname, "../..");

function walk(dir, out = []) {
  for (const entry of readdirSync(dir, { withFileTypes: true })) {
    if (entry.name === "node_modules" || entry.name === "target" || entry.name === ".git") continue;
    const path = join(dir, entry.name);
    if (entry.isDirectory()) walk(path, out);
    else if (entry.name.endsWith(".md")) out.push(path);
  }
  return out;
}

const broken = [];
for (const file of walk(repoRoot)) {
  const text = readFileSync(file, "utf8");
  const linkPattern = /\[[^\]]*\]\(([^)]+)\)/g;
  let match;
  while ((match = linkPattern.exec(text))) {
    const link = match[1].trim();
    if (
      !link ||
      link.startsWith("http://") ||
      link.startsWith("https://") ||
      link.startsWith("#") ||
      link.startsWith("mailto:")
    ) {
      continue;
    }
    const clean = link.split("#")[0];
    if (!clean) continue;
    const target = normalize(join(dirname(file), clean));
    if (!existsSync(target)) {
      broken.push(`${relative(repoRoot, file)} -> ${link}`);
    }
  }
}

if (broken.length > 0) {
  for (const item of broken) console.error(item);
  console.error(`check-links: ${broken.length} broken link(s)`);
  process.exit(1);
}
console.log("check-links: all relative links resolve");
