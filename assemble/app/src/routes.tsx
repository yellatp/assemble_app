import {
  Award,
  BookOpen,
  House,
  ListChecks,
  Settings,
  TrendingUp,
  UserRound,
  type LucideIcon,
} from "lucide-react";
import type { ProfileView } from "./mission-api";

export type RouteId =
  | "home"
  | "onboarding"
  | "targets"
  | "progress"
  | "missions"
  | "passport"
  | "profile"
  | "settings"
  | "docs";

export type SettingsSection = "appearance" | "ai" | "diagnostics" | "about" | "help";

export type AppRoute = {
  id: RouteId;
  path: string;
  label: string;
  icon: LucideIcon;
  section: "learn" | "application" | "support";
  sidebar: boolean;
};

export const settingsSections: { id: SettingsSection; label: string; path: string }[] = [
  { id: "appearance", label: "Appearance", path: "/settings/appearance" },
  { id: "ai", label: "AI Assistant", path: "/settings/ai" },
  { id: "diagnostics", label: "Diagnostics", path: "/settings/diagnostics" },
  { id: "about", label: "About", path: "/settings/about" },
  { id: "help", label: "Help", path: "/settings/help" },
];

export const routes: AppRoute[] = [
  { id: "home", path: "/home", label: "Dashboard", icon: House, section: "learn", sidebar: true },
  {
    id: "missions",
    path: "/missions",
    label: "Tasks",
    icon: ListChecks,
    section: "learn",
    sidebar: true,
  },
  {
    id: "progress",
    path: "/progress",
    label: "Progress",
    icon: TrendingUp,
    section: "learn",
    sidebar: true,
  },
  {
    id: "passport",
    path: "/passport",
    label: "Passport",
    icon: Award,
    section: "application",
    sidebar: true,
  },
  {
    id: "profile",
    path: "/profile",
    label: "Profile",
    icon: UserRound,
    section: "application",
    sidebar: true,
  },
  {
    id: "settings",
    path: "/settings/appearance",
    label: "Settings",
    icon: Settings,
    section: "application",
    sidebar: true,
  },
  {
    id: "docs",
    path: "/docs",
    label: "Docs",
    icon: BookOpen,
    section: "support",
    sidebar: true,
  },
  {
    id: "onboarding",
    path: "/onboarding",
    label: "Get started",
    icon: UserRound,
    section: "learn",
    sidebar: false,
  },
  {
    id: "targets",
    path: "/targets",
    label: "Targets",
    icon: ListChecks,
    section: "learn",
    sidebar: false,
  },
];

export type ResolvedRoute = {
  id: RouteId;
  path: string;
  section?: SettingsSection;
  missionId?: string;
};

export function normalizePath(pathname: string): string {
  if (!pathname || pathname === "/") return "/home";
  return pathname.length > 1 && pathname.endsWith("/") ? pathname.slice(0, -1) : pathname;
}

export function resolveLaunchRoute(profile: ProfileView | null, pathname: string): string {
  const path = normalizePath(pathname);
  return profile === null && path !== "/onboarding" ? "/onboarding" : path;
}

export function resolveRoute(pathname: string): ResolvedRoute {
  const path = normalizePath(pathname);
  const exact = routes.find((route) => route.path === path);
  if (exact) return { id: exact.id, path: exact.path };

  if (path.startsWith("/settings/")) {
    const requested = path.slice("/settings/".length) as SettingsSection;
    const section = settingsSections.find((item) => item.id === requested)?.id ?? "appearance";
    return { id: "settings", path: `/settings/${section}`, section };
  }

  if (path.startsWith("/missions/")) {
    const missionId = path.slice("/missions/".length);
    if (missionId) return { id: "missions", path, missionId };
  }

  return { id: "home", path: "/home" };
}
