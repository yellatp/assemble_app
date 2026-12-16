import { describe, expect, it } from "vitest";
import type { ProfileView } from "../src/mission-api";
import {
  normalizePath,
  resolveLaunchRoute,
  resolveRoute,
  routes,
  settingsSections,
} from "../src/routes";

describe("routes", () => {
  it("exposes the learner navigation in order", () => {
    expect(routes.filter((route) => route.sidebar).map((route) => route.label)).toEqual([
      "Home",
      "Progress",
      "Missions",
      "Download path",
      "Interview Studio",
      "History",
      "Evidence",
      "Profile",
      "Settings",
      "Help",
    ]);
  });

  it("uses the approved paths exactly once", () => {
    expect(routes.filter((route) => route.id === "missions").map((route) => route.path)).toEqual([
      "/missions",
    ]);
    expect(new Set(routes.map((route) => route.path)).size).toBe(routes.length);
  });

  it("exposes onboarding and targets without changing the sidebar", () => {
    expect(
      routes
        .filter((route) => route.id === "onboarding" || route.id === "targets")
        .map((route) => ({ id: route.id, path: route.path, sidebar: route.sidebar })),
    ).toEqual([
      { id: "onboarding", path: "/onboarding", sidebar: false },
      { id: "targets", path: "/targets", sidebar: false },
    ]);
    expect(resolveRoute("/onboarding")).toEqual({ id: "onboarding", path: "/onboarding" });
    expect(resolveRoute("/targets")).toEqual({ id: "targets", path: "/targets" });
  });

  it("redirects a first launch to onboarding", () => {
    expect(resolveLaunchRoute(null, "/home")).toBe("/onboarding");
    expect(resolveLaunchRoute(null, "/")).toBe("/onboarding");
    expect(resolveLaunchRoute(null, "/onboarding")).toBe("/onboarding");
    const profile = { id: "profile-1" } as ProfileView;
    expect(resolveLaunchRoute(profile, "/")).toBe("/home");
    expect(resolveLaunchRoute(profile, "/targets")).toBe("/targets");
  });

  it("exposes only working settings sections", () => {
    expect(settingsSections.map((section) => section.id)).toEqual([
      "appearance",
      "ai",
      "diagnostics",
      "about",
    ]);
  });

  it("resolves settings and mission detail paths", () => {
    expect(resolveRoute("/settings/diagnostics")).toEqual({
      id: "settings",
      path: "/settings/diagnostics",
      section: "diagnostics",
    });
    expect(resolveRoute("/missions/starter")).toEqual({
      id: "missions",
      path: "/missions/starter",
      missionId: "starter",
    });
    expect(normalizePath("/")).toBe("/home");
    expect(resolveRoute("/unknown").path).toBe("/home");
  });
});
