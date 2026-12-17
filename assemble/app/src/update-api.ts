import { check } from "@tauri-apps/plugin-updater";

export type AppUpdateStatus =
  | { state: "available"; version: string }
  | { state: "up-to-date" }
  | { state: "error"; message: string };

/**
 * Checks the signed Tauri updater endpoint for a newer version. Never throws:
 * network failures and dev/placeholder endpoints resolve to `error` so the UI
 * can show a calm "couldn't check" message instead of failing the app.
 */
export async function checkForAppUpdate(): Promise<AppUpdateStatus> {
  try {
    const update = await check();
    if (update) return { state: "available", version: update.version };
    return { state: "up-to-date" };
  } catch (error) {
    return {
      state: "error",
      message: error instanceof Error ? error.message : String(error),
    };
  }
}
