# core-ui

The interface package for Assemble screens.

Setup, Downloads, Diagnostic, Mission Board, Workspace and Passport are implemented pack/core screens. Workspace provides the seven-step mission flow; Setup, Diagnostic and Mission Board use Rust-owned path and queue data; Downloads performs signed delivery; Passport renders evidence and export controls.

The learner shell and its N3 onboarding/profile/target screens live separately in `app/src/App.tsx` and `app/src/screens/`. Check the active route before treating a core-ui screen as reachable from the learner shell.
