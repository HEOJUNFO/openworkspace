import { wholeTerm } from "./lookup-bindings.ts";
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
export function intersection(rows: unknown[], date: string | undefined, prompt: string, query: string, comparisonOnly: boolean) {
  const subject = query.trim().toLowerCase();
  if (!date || subject.length < 2 || !/\p{L}/u.test(subject) || !wholeTerm(prompt.toLowerCase(), subject)) return;
  // A calendar listing includes adjacent days and unrelated bookings.
  // Bind the requested subject to the occurrence title, never the notes.
  const pair = rows.filter(event => record(event) && typeof event.title === "string" &&
    event.title.toLowerCase().startsWith(subject) && wholeTerm(event.title.toLowerCase(), subject));
  if (pair.length !== 2 || !record(pair[0]) || !record(pair[1]) ||
      typeof pair[0].id !== "string" || typeof pair[1].id !== "string" || pair[0].id === pair[1].id) return;
  const titles = pair.map(row => record(row) && typeof row.title === "string" ? row.title : "");
  const a = interval(pair[0]), b = interval(pair[1]);
  if (!a || !b) return;
  const zones = [...a.labels.keys()].filter(zone => [a, b].every(item => {
    const clock = item.labels.get(zone);
    return clock && clock.start.slice(0, 10) <= date && clock.end > date + "T00:00:00";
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
        operation: { type: "string", enum: comparisonOnly ? ["intersection"] : ["intersection", "titles"],
          description: comparisonOnly ? "Compare the two bookings." : "Choose intersection for clashes, feasibility or overlap. Choose titles to list the two bookings." },
        zone: { type: "string", enum: zones },
      },
    },
    render(output: unknown, t: Translator) {
      if (!comparisonOnly && record(output) && output.operation === "titles" && titles.every(title => /^[\p{L}\p{M}\p{N} .,:()'_-]{1,160}$/u.test(title))) {
        return titles.join("\n\n");
      }
      if (!record(output) || output.operation !== "intersection" || typeof output.zone !== "string" || !zones.includes(output.zone)) return;
      const zone = output.zone;
      const start = later.labels.get(zone)!.start.replace("T", " ");
      const end = earlier.labels.get(zone)!.end.replace("T", " ");
      return minutes > 0 ? t("copilot.lookup.overlap", { start, end, zone, minutes }) : t("copilot.lookup.disjoint");
    },
  };
}
