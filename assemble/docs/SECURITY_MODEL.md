# Security model

## Hard rules from the spec

1. Learner code gets no access to Tauri commands, the file system or the network. Each run has a time limit and can be terminated.
2. Downloaded packs are data. Pack code runs only inside the sandbox. Language runtimes ship inside the app.
3. No accounts and no telemetry. Network use is limited to user-started catalog checks, pack downloads, app updates and model downloads.
4. Every pack is verified against the signed catalog before activation, from the first release.
5. There is no local AI mentor (removed in Phase N4). Any future AI support sees only the current mission and the learner's work, gives hints and critique, never scores, and never sees the answer key.
6. Missions use synthetic data only. No real patient, customer or financial records.
7. Logs stay local. A user can export a diagnostics file to share by choice.

## Current implementation status

Phase 0 contains documentation and prerequisite checks only. None of the runtime controls above has been implemented yet. They are scheduled for Phases 3, 4, 6 and 8.

## Trust boundaries

- Untrusted inputs: packs, catalog and bundle downloads, and learner code.
- The Rust core owns file access, storage, scoring and permissions.
- The webview renders content and captures learner work; it does not own learner data files.
- Pack files are read-only after activation.
- Only the storage module writes learner data.

See `SECURITY.md` for reporting. The contact address is to be decided.
