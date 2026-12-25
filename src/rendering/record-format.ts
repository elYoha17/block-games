import type { RecordValue } from "../types";

export function formatScore(score: number | null | undefined): string {
  return score == null || score === 0 ? "-" : String(score).padStart(6, "0");
}

export function formatRecord(record: RecordValue): string {
  switch (record.kind) {
    case "known": return formatScore(record.score);
    case "missing": return "-";
    case "unavailable": return "Indisponible";
  }
}
