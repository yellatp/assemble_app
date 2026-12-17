// Fails when the role catalog (assemble/starter-pack/roles/catalog.yaml) and the
// delivery paths (assemble-packs/paths.yaml) disagree about which roles are
// available. Both files must derive from the same set of available roles.
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { parse } from "yaml";

const repoRoot = resolve(import.meta.dirname, "../..");

function readYaml(path) {
  return parse(readFileSync(path, "utf8"));
}

function availableInPaths(document) {
  const families = document?.path_families ?? [];
  const availableFamilies = new Set();
  const specializations = new Set();
  for (const family of families) {
    if (family.availability === "available") {
      availableFamilies.add(family.id);
      for (const specialization of family.specializations ?? []) {
        specializations.add(specialization.id);
      }
    }
  }
  return { availableFamilies, specializations };
}

function availableInCatalog(document) {
  const availableFamilies = new Set(
    (document?.families ?? []).filter((family) => family.available).map((family) => family.id),
  );
  const specializations = new Set(
    (document?.specializations ?? [])
      .filter((specialization) => specialization.available)
      .map((specialization) => specialization.id),
  );
  return { availableFamilies, specializations };
}

function sameSet(label, left, right) {
  const a = [...left].sort();
  const b = [...right].sort();
  if (JSON.stringify(a) !== JSON.stringify(b)) {
    console.error(`check-availability: ${label} disagree`);
    console.error(`  paths.yaml:   ${a.join(", ") || "(none)"}`);
    console.error(`  catalog.yaml: ${b.join(", ") || "(none)"}`);
    return false;
  }
  return true;
}

const paths = availableInPaths(readYaml(resolve(repoRoot, "assemble-packs/paths.yaml")));
const catalog = availableInCatalog(
  readYaml(resolve(repoRoot, "assemble/starter-pack/roles/catalog.yaml")),
);

const familiesOk = sameSet(
  "available families",
  paths.availableFamilies,
  catalog.availableFamilies,
);
const specializationsOk = sameSet(
  "available specializations",
  paths.specializations,
  catalog.specializations,
);

if (!familiesOk || !specializationsOk) {
  console.error("check-availability: keep paths.yaml and catalog.yaml in sync");
  process.exit(1);
}
console.log("check-availability: paths.yaml and catalog.yaml agree");
