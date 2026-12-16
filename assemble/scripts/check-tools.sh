#!/bin/sh
set -u

failures=0

report() {
  printf '%s: %s %s\n' "$1" "$2" "$3"
  case "$2" in
    FOUND|NOT\ APPLICABLE) ;;
    *) failures=$((failures + 1)) ;;
  esac
}

if command -v git >/dev/null 2>&1; then
  report 'Git' 'FOUND' "$(git --version 2>&1)"
else
  report 'Git' 'MISSING' 'Install Git before continuing.'
fi

if command -v node >/dev/null 2>&1; then
  node_version=$(node --version 2>&1)
  node_major=$(printf '%s' "$node_version" | sed -n 's/^v\([0-9][0-9]*\)\..*/\1/p')
  case "$node_major" in
    22|24|26) report 'Node.js' 'FOUND' "$node_version (LTS)" ;;
    *) report 'Node.js' 'NOT LTS' "$node_version (expected LTS major 22, 24 or 26)" ;;
  esac
else
  report 'Node.js' 'MISSING' 'Install Node.js LTS with npm.'
fi

if command -v npm >/dev/null 2>&1; then
  report 'npm' 'FOUND' "$(npm --version 2>&1)"
else
  report 'npm' 'MISSING' 'npm ships with Node.js LTS.'
fi

if command -v rustup >/dev/null 2>&1 && command -v rustc >/dev/null 2>&1 && command -v cargo >/dev/null 2>&1; then
  rustup_version=$(rustup --version 2>&1)
  rustc_version=$(rustc --version 2>&1)
  cargo_version=$(cargo --version 2>&1)
  active_toolchain=$(rustup show active-toolchain 2>&1)
  rust_minor=$(printf '%s' "$rustc_version" | sed -n 's/^rustc 1\.\([0-9][0-9]*\)\..*/\1/p')
  rust_major=$(printf '%s' "$rustc_version" | sed -n 's/^rustc \([0-9][0-9]*\)\..*/\1/p')
  if [ "$rust_major" -gt 1 ] 2>/dev/null || { [ "$rust_major" = 1 ] && [ "$rust_minor" -ge 90 ] 2>/dev/null; }; then
    report 'Rust stable' 'FOUND' "$rustc_version | $cargo_version | $rustup_version | active: $active_toolchain"
  else
    report 'Rust stable' 'BELOW 1.90' "$rustc_version | $cargo_version | $rustup_version | active: $active_toolchain"
  fi
else
  report 'Rust stable' 'MISSING' 'Install Rust stable 1.90+ through rustup.'
fi

if [ "$(uname -s)" = 'Darwin' ]; then
  if command -v xcode-select >/dev/null 2>&1; then
    report 'Xcode Command Line Tools' 'FOUND' "$(xcode-select -p 2>&1)"
  else
    report 'Xcode Command Line Tools' 'MISSING' 'Run xcode-select --install.'
  fi
else
  report 'Xcode Command Line Tools' 'NOT APPLICABLE' 'This check runs only on macOS.'
fi

if [ "$failures" -gt 0 ]; then
  printf 'RESULT: FAIL (%s failed checks)\n' "$failures"
  exit 1
fi

printf 'RESULT: PASS (all required checks found)\n'
exit 0
