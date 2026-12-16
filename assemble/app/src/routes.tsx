import {
  BadgeCheck,
  CircleQuestionMark,
  Clock,
  Download,
  House,
  ListChecks,
  Mic,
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
  | "path"
  | "interview"
  | "history"
  | "evidence"
  | "profile"
  | "settings"
  | "help";

export type SettingsSection = "appearance" | "diagnostics" | "ai" | "about";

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
  { id: "ai", label: "AI", path: "/settings/ai" },
  { id: "diagnostics", label: "Diagnostics", path: "/settings/diagnostics" },
  { id: "about", label: "About", path: "/settings/about" },
];

export const routes: AppRoute[] = [
  { id: "home", path: "/home", label: "Home", icon: House, section: "learn", sidebar: true },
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
  {
    id: "progress",
    path: "/progress",
    label: "Progress",
    icon: TrendingUp,
    section: "learn",
    sidebar: true,
  },
  {
    id: "missions",
    path: "/missions",
    label: "Missions",
    icon: ListChecks,
    section: "learn",
    sidebar: true,
  },
  {
    id: "path",
    path: "/path",
    label: "Download path",
    icon: Download,
    section: "learn",
    sidebar: true,
  },
  {
    id: "interview",
    path: "/interview",
    label: "Interview Studio",
    icon: Mic,
    section: "learn",
    sidebar: true,
  },
  {
    id: "history",
    path: "/history",
    label: "History",
    icon: Clock,
    section: "learn",
    sidebar: true,
  },
  {
    id: "evidence",
    path: "/evidence",
    label: "Evidence",
    icon: BadgeCheck,
    section: "learn",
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
    id: "help",
    path: "/help",
    label: "Help",
    icon: CircleQuestionMark,
    section: "support",
    sidebar: true,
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
