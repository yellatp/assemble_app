import { describe, expect, it } from "vitest";
import { calculateReadiness } from "../src/readiness";
import type { PassportView } from "../src/mission-api";

function passportWith(
  summaries: Array<{
    thinking: number;
    judgment: number;
    practical: number;
    passed: boolean;
  }>,
): PassportView {
  return {
    profile: "Local Learner",
    selectedPath: null,
    installedPacks: [],
    attempts: summaries.map((summary, index) => ({
      attempt: {
        id: `attempt-${index}`,
        profileId: "profile",
        missionId: `mission-${index}`,
        missionVersion: "1",
        packVersion: "1",
        sectorId: null,
        step: "reflect",
        hintsUsed: 0,
        assisted: false,
        startedAt: 0,
        updatedAt: 0,
        completed: summary.passed,
      },
      submissions: [],
      scores: [],
      summary: {
        thinking: summary.thinking,
        judgment: summary.judgment,
        practical: summary.practical,
        critical_passed: summary.passed,
        passed: summary.passed,
      },
      checks: [],
    })),
    totalHintsUsed: 0,
    selfReviewedCheckpoints: 0,
  };
}

describe("calculateReadiness", () => {
  it("returns zeroed dimensions when no mission is passed", () => {
    expect(calculateReadiness(null)).toEqual({
      overall: 0,
      thinking: 0,
      judgment: 0,
      practical: 0,
      completed: 0,
    });
  });

  it("averages passed attempts by dimension", () => {
    const readiness = calculateReadiness(
      passportWith([
        { thinking: 80, judgment: 60, practical: 40, passed: true },
        { thinking: 60, judgment: 80, practical: 60, passed: true },
        { thinking: 100, judgment: 100, practical: 100, passed: false },
      ]),
    );
    expect(readiness).toEqual({
      overall: 64,
      thinking: 70,
      judgment: 70,
      practical: 50,
      completed: 2,
    });
  });
});
