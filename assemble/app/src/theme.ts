export type ThemeSetting = "system" | "light" | "dark";

const STORAGE_KEY = "assemble.theme";

export function loadThemeSetting(): ThemeSetting {
  try {
    const value = window.localStorage.getItem(STORAGE_KEY);
    if (value === "system" || value === "light" || value === "dark") return value;
  } catch {
    return "system";
  }
  return "system";
}

export function saveThemeSetting(value: ThemeSetting): void {
  try {
    window.localStorage.setItem(STORAGE_KEY, value);
  } catch {
    return;
  }
}

export function applyThemeSetting(value: ThemeSetting): () => void {
  const query = window.matchMedia("(prefers-color-scheme: dark)");
  const update = () => {
    const dark = value === "dark" || (value === "system" && query.matches);
    document.documentElement.dataset.theme = dark ? "dark" : "light";
  };
  update();
  query.addEventListener("change", update);
  return () => query.removeEventListener("change", update);
}
