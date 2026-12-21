import type { copilotMessages } from "./run-messages.ts";

type Translator = Awaited<ReturnType<typeof copilotMessages>>;
type Row = Record<string, unknown>;
const record = (value: unknown): value is Row => !!value && typeof value === "object" && !Array.isArray(value);

function interval(event: unknown) {
  if (!record(event) || !record(event.time) || !Array.isArray(event.clocks)) return;
  const { start, end, durationMinutes } = event;
  if (typeof start !== "string" || typeof end !== "string" || !start.endsWith("Z") || !end.endsWith("Z")) return;
  const from = Date.parse(start), to = Date.parse(end);
  if (from >= to || (to - from) / 60000 !== durationMinutes) return;
  const labels = new Map<string, { start: string; end: string }>();
  const local = /^\d{4}-\d\d-\d\dT\d\d:\d\d(?::\d\d(?:\.\d+)?)?$/;
  for (const clock of event.clocks) {
    if (!record(clock) || typeof clock.zone !== "string" || typeof clock.start !== "string" ||
        typeof clock.end !== "string" || !local.test(clock.start) || !local.test(clock.end) || labels.has(clock.zone)) return;
    labels.set(clock.zone, { start: clock.start, end: clock.end });
  }
  return { from, to, labels };
}

/** Calendar supplies the instants and their display clocks. The model
 * chooses the operation and display zone, never the result or its polarity. */
export function intersection(rows: unknown[], date?: string) {
  if (rows.length !== 2) return;
  const a = interval(rows[0]), b = interval(rows[1]);
  if (!a || !b) return;
  const zones = [...a.labels.keys()].filter(zone => [a, b].every(item => {
    const clock = item.labels.get(zone);
    return clock && date && clock.start.slice(0, 10) <= date && clock.end > date + "T00:00:00";
  }));
  if (!zones.length) return;
  const later = a.from >= b.from ? a : b;
  const earlier = a.to <= b.to ? a : b;
  const minutes = (earlier.to - later.from) / 60000;
  if (!Number.isSafeInteger(minutes)) return;
  return {
    schema: {
      type: "object", additionalProperties: false, required: ["operation", "zone"],
      properties: {
        operation: { type: "string", enum: ["intersection"],
          description: "Choose intersection for simultaneous availability, clashes or overlap. The server determines feasibility, times and duration." },
        zone: { type: "string", enum: zones },
      },
    },
    render(output: unknown, t: Translator) {
      if (!record(output) || output.operation !== "intersection" || typeof output.zone !== "string" || !zones.includes(output.zone)) return;
      const zone = output.zone;
      const start = later.labels.get(zone)!.start.replace("T", " ");
      const end = earlier.labels.get(zone)!.end.replace("T", " ");
      return minutes > 0 ? t("copilot.lookup.overlap", { start, end, zone, minutes }) : t("copilot.lookup.disjoint");
    },
  };
}
