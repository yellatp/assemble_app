import { invoke } from "@tauri-apps/api/core";
import type { AppConfig } from "@assemble/schemas";

export type { AppConfig };

export function loadAppConfig(): Promise<AppConfig> {
  return invoke<AppConfig>("get_app_config");
}
