# app/src

Frontend entry points, learner routes, styles, native command wrappers and mission/profile implementations.

- `main.tsx`, `App.tsx`, `routes.tsx` and `styles.css` mount the learner shell: Dashboard, Tasks, Progress, Passport, Profile, Settings and Docs, plus onboarding and target management.
- `screens/LearnerSetupScreens.tsx` implements onboarding, profile fields and target management; `screens/LearnerScreens.tsx` supplies Home and shared exports; `screens/DiagnosticsChecks.tsx` gates technical checks behind Settings > Diagnostics.
- `config.ts` loads config through the Rust `get_app_config` command.
- `mission-api.ts` wraps mission listing/opening, developer-local loading, starter proof, attempts, submissions, evidence, hints, drafts and profile/target commands.
- `StarterWorkspace.tsx` exports `MissionWorkspace` and retains the three-pane seven-step flow for a selected mission version; `StarterProof.tsx` runs the offline proof. These are not automatically reachable from every learner-shell route.
- `logging.ts` forwards local console output to the Tauri log plugin.
- `RunnerSpike.tsx` runs sandbox self-tests and reports status through the native window title and local log for diagnostics.
