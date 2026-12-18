# e2e/uia

Windows-only live GUI proof, separate from the Vitest suites.

- `n3-onboarding-proof.ps1` — PowerShell UI Automation that drives the real installed app through
  onboarding (profile → first target → second target → switch → archive → restart persistence).
- Uses keyboard combo selection and ListItem-prefix scoping because WebView2 exposes native
  `<select>` options in a separate popup HWND.

Run manually from a built app (not in CI; not cross-platform). It exercises the command surface in
`docs/index/commands.json` (e.g. `get_profile`, `save_profile`, `add_target`, `set_active_target`).
