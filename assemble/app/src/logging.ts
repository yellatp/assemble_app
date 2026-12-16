import { attachConsole, error, info } from "@tauri-apps/plugin-log";

const recent: string[] = [];

export function recentErrors(): string[] {
  return [...recent];
}

export async function startLogging(): Promise<() => void> {
  const detach = await attachConsole();
  await info("Assemble skeleton started");
  return detach;
}

export async function logError(message: string): Promise<void> {
  recent.push(message);
  if (recent.length > 20) recent.shift();
  await error(message);
}

export async function logInfo(message: string): Promise<void> {
  await info(message);
}
