import type { RecordValue } from "../types";

export function formatRecord(record: RecordValue): string {
  switch (record.kind) {
    case "known": return String(record.score).padStart(6, "0");
    case "missing": return "—";
    case "unavailable": return "Indisponible";
  }
}
