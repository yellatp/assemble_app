# core-ui/src/screens

- `Setup.tsx` collects path, band and sector choices from core-provided options.
- `Diagnostic.tsx` renders the five-question diagnostic and saves answers through core commands.
- `Downloads.tsx` runs signed catalog fetch, install, update, removal and offline bundle actions.
- `MissionBoard.tsx` lists the planned queue and emits a selected mission key.
- `Workspace.tsx` implements the three-pane, seven-step mission flow with evidence, citations, hints and reveal gating.
- `Passport.tsx` renders learner evidence with print/export, backup, restore and diagnostics controls.

These screens are implemented; the separate learner shell in `app/src/` still has intentional empty states for some routes.
