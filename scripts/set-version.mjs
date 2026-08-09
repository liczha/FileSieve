/**
 * Sets the release version in the three places that must agree:
 * package.json, src-tauri/Cargo.toml and src-tauri/tauri.conf.json.
 *
 * They drift the moment anyone bumps them by hand, and a mismatch produces
 * installers whose file names disagree with the app's own About box.
 *
 * Usage: node scripts/set-version.mjs 0.2.0
 */

import { readFileSync, writeFileSync } from "node:fs";
import { resolve, dirname } from "node:path";
import { fileURLToPath } from "node:url";

const version = process.argv[2];
if (!version || !/^\d+\.\d+\.\d+(-[0-9A-Za-z.-]+)?$/.test(version)) {
  console.error("usage: node scripts/set-version.mjs <semver>   e.g. 0.2.0");
  process.exit(1);
}

const root = resolve(dirname(fileURLToPath(import.meta.url)), "..");

/**
 * Rewrites the first match of `pattern` in `relPath`. Fails loudly when the
 * pattern matches nothing — a silently skipped file is how the three versions
 * drift apart in the first place. Re-running with the current version is a
 * no-op, not an error.
 */
function edit(relPath, pattern, replacement) {
  const path = resolve(root, relPath);
  const before = readFileSync(path, "utf8");
  if (!pattern.test(before)) {
    console.error(`! ${relPath}: no version field matched — check it by hand`);
    process.exitCode = 1;
    return;
  }
  writeFileSync(path, before.replace(pattern, replacement));
  console.log(`  ${relPath}`);
}

console.log(`Setting version ${version} in:`);

edit("package.json", /("version":\s*")[^"]+(")/, `$1${version}$2`);

edit("src-tauri/tauri.conf.json", /("version":\s*")[^"]+(")/, `$1${version}$2`);

// Anchored to the line start so it hits the `[package]` version and never a
// dependency's.
edit("src-tauri/Cargo.toml", /^version = ".*"$/m, `version = "${version}"`);

console.log(`
Next:
  npm install --package-lock-only   # refresh the lock file
  # add the release notes to CHANGELOG.md
  git commit -am "Release v${version}"
  git tag v${version} && git push origin main --tags`);
