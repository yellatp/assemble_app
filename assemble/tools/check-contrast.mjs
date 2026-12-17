// Asserts that every text/background token pair used for body text or section
// accents meets WCAG 2.1 AA (4.5:1) in both themes. Reads the colour tokens
// from app/src/tokens.css so the values cannot drift from the stylesheet.
import { readFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const tokensPath = resolve(here, "../app/src/tokens.css");

const MIN_RATIO = 4.5;

function parseRule(css, selector) {
  const marker = `${selector}{`;
  const open = css.indexOf(marker);
  if (open === -1) throw new Error(`missing rule "${selector}" in ${tokensPath}`);
  const start = open + marker.length;
  const close = css.indexOf("}", start);
  if (close === -1) throw new Error(`unterminated rule "${selector}" in ${tokensPath}`);
  const body = css.slice(start, close);
  const tokens = {};
  for (const match of body.matchAll(/(--[\w-]+)\s*:\s*([^;]+);/g)) {
    tokens[match[1]] = match[2].trim();
  }
  return tokens;
}

function luminance(hex) {
  const value = hex.replace("#", "");
  if (!/^[0-9a-fA-F]{6}$/.test(value)) throw new Error(`bad hex colour: ${hex}`);
  const channels = [0, 2, 4].map((i) => parseInt(value.slice(i, i + 2), 16) / 255);
  const linear = channels.map((channel) =>
    channel <= 0.03928 ? channel / 12.92 : ((channel + 0.055) / 1.055) ** 2.4,
  );
  return 0.2126 * linear[0] + 0.7152 * linear[1] + 0.0722 * linear[2];
}

function ratio(foreground, background) {
  const a = luminance(foreground);
  const b = luminance(background);
  const lighter = Math.max(a, b);
  const darker = Math.min(a, b);
  return (lighter + 0.05) / (darker + 0.05);
}

const css = readFileSync(tokensPath, "utf8");
const light = parseRule(css, ":root");
const dark = { ...light, ...parseRule(css, ':root[data-theme="dark"]') };

// Text pairs that ship in the UI (body text, muted text, section accents,
// button labels, status colours). Each must hit WCAG AA against its backdrop.
const pairs = [
  ["--ink", "--surface"],
  ["--ink", "--bg"],
  ["--muted", "--surface"],
  ["--muted", "--bg"],
  ["--side-ink", "--side-bg"],
  ["--side-muted", "--side-bg"],
  ["--on-primary", "--primary"],
  ["--primary", "--surface"],
  ["--success", "--surface"],
  ["--success", "--side-bg"],
  ["--danger", "--surface"],
  ["--warn", "--surface"],
  ["--warn", "--side-bg"],
  ["--teal", "--side-bg"],
];

let failures = 0;
for (const [name, tokens] of [
  ["light", light],
  ["dark", dark],
]) {
  for (const [foreground, background] of pairs) {
    const value = ratio(tokens[foreground], tokens[background]);
    const ok = value >= MIN_RATIO;
    console.log(
      `${ok ? "ok  " : "FAIL"} ${name} ${foreground} on ${background}: ${value.toFixed(2)}:1`,
    );
    if (!ok) failures += 1;
  }
}

if (failures > 0) {
  console.error(`\ncheck-contrast: ${failures} token pair(s) below ${MIN_RATIO}:1`);
  process.exit(1);
}
console.log(`\ncheck-contrast: all ${pairs.length * 2} pairs meet WCAG AA (${MIN_RATIO}:1)`);
