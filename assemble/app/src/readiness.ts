import type { PassportView } from "./mission-api";

export type ReadinessScores = {
  overall: number;
  thinking: number;
  judgment: number;
  practical: number;
  completed: number;
};

function average(values: number[]): number {
  if (values.length === 0) return 0;
  return Math.round(values.reduce((total, value) => total + value, 0) / values.length);
}

export function calculateReadiness(passport: PassportView | null): ReadinessScores {
  const passed = (passport?.attempts ?? []).filter((entry) => entry.summary?.passed);
  return {
    overall: average(
      passed.map((entry) => {
        const summary = entry.summary;
        if (!summary) return 0;
        return Math.round((summary.thinking + summary.judgment + summary.practical) / 3);
      }),
    ),
    thinking: average(passed.map((entry) => entry.summary?.thinking ?? 0)),
    judgment: average(passed.map((entry) => entry.summary?.judgment ?? 0)),
    practical: average(passed.map((entry) => entry.summary?.practical ?? 0)),
    completed: passed.length,
  };
}
