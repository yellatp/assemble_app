# app

The Tauri 2, React, TypeScript and Vite application shell.

- `app.config.yaml` is bundled as a resource and loaded through the Rust `get_app_config` command.
- `src/App.tsx` and `src/routes.tsx` implement the learner shell, onboarding/profile/target routing, settings and loading/error states. Dashboard, Missions, Interview Studio, History, Passport and Help currently render intentional empty states in this shell.
- `src/screens/LearnerSetupScreens.tsx` owns N3 onboarding, profile and target interactions; `LearnerScreens.tsx` provides Home and re-exports those components; `DiagnosticsChecks.tsx` contains on-demand technical checks under Settings.
- `src/StarterWorkspace.tsx` retains the three-pane, seven-step mission implementation and `src/StarterProof.tsx` the offline proof; check current routing before treating them as learner-shell screens.
- `src/mission-api.ts` wraps mission, profile/target, submission, evidence, hint and draft Tauri commands.
- `src/RunnerSpike.tsx` runs sandbox self-tests and reports status through the native window title and local log for diagnostics.
- Local console forwarding and startup logging use `@tauri-apps/plugin-log`.
- Build output is written to the workspace `target/` directory; web output is written to `app/dist/`.
