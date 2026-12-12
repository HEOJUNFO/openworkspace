import assert from "node:assert/strict";
import { test } from "node:test";
import { OPEN_WORKSPACE_FRAGMENT_CONFORMS_TO, toWebAnnotationTarget } from "@open-workspace/core/anchors";
import { isPassageAnchor } from "@open-workspace/core/knowledge";
import type { ExecutionContext } from "@open-workspace/core/context";
import { createTimeService } from "@open-workspace/intl/time";
import type { Authorization, Reach } from "@open-workspace/server-core/authorization";
import { createRegistry } from "@open-workspace/server-core/capabilities";
import { CALENDAR, EVENT, calendarAccess } from "./access.ts";
import { buildCalendarEventAnchor, calendarKnowledge } from "./knowledge.ts";
import { memoryCalendar } from "./memory.ts";
import type { EventRecord } from "./repository.ts";

test("buildCalendarEventAnchor emits a valid calendarEvent anchor mapped to a W3C SpecificResource (E.8, E.10)", () => {
  const anchor = buildCalendarEventAnchor(
    { id: "evt-42", calendar: "primary:ada" },
    { start: "2031-05-16T09:00:00.000Z" },
  );
  assert.deepEqual(anchor, {
    kind: "calendarEvent",
    calendarId: "primary:ada",
    eventId: "evt-42",
    occurrence: "2031-05-16T09:00:00.000Z",
  });
  assert.equal(isPassageAnchor(anchor), true);

  const webTarget = toWebAnnotationTarget("urn:open-workspace:calendar.event:evt-42", anchor!, "4");
  assert.equal(typeof webTarget, "object");
  if (typeof webTarget !== "string") {
    assert.equal(webTarget.type, "SpecificResource");
    assert.equal(webTarget.revision, "4");
    assert.deepEqual(webTarget.selector, {
      type: "FragmentSelector",
      value: "calendarEvent=primary%3Aada/evt-42/2031-05-16T09%3A00%3A00.000Z",
      conformsTo: OPEN_WORKSPACE_FRAGMENT_CONFORMS_TO,
    });
  }

  // Without occurrence: still valid
  const seriesOnly = buildCalendarEventAnchor({ id: "evt-42", calendar: "primary:ada" });
  assert.deepEqual(seriesOnly, { kind: "calendarEvent", calendarId: "primary:ada", eventId: "evt-42" });
  assert.equal(isPassageAnchor(seriesOnly), true);
});

test("indexed Calendar search checks each placement in a fresh batch and admits program reads in order", async t => {
  const repository = memoryCalendar(), registry = createRegistry();
  const workspace = "studio";
  const context: ExecutionContext = { workspace, actor: { kind: "service", id: "reader", name: "Reader" },
    channel: "http", scopes: ["read"], requestId: "calendar-search" };
  const calendar = { id: "work", workspace, owner: "ada", name: "Work", primary: false, color: "#039be5",
    organization: "none" as const, version: 1, createdAt: 1, updatedAt: 1 };
  await repository.putCalendar(calendar);
  await repository.putCalendar({ ...calendar, id: "mirror", googleSync: { accountId: "account", label: "Google", enabled: true } });
  const event = (id: string, options: Partial<EventRecord> = {}): EventRecord => ({
    id, workspace, calendar: "work", title: id, attendees: [], attachments: [], busy: true, visibility: "default",
    series: { uid: id, time: { kind: "allDay", start: "2031-05-16", end: "2031-05-17" } },
    firstAt: 0, lastAt: null, version: 1, createdBy: "ada", createdAt: 1, updatedAt: 1, ...options,
  });
  await repository.putEvent(event("open"));
  await repository.putEvent(event("denied"));
  await repository.putEvent(event("private", { visibility: "private" }));
  await repository.putEvent(event("guest", { visibility: "private", attendees: ["reader"], version: 2 }));
  await repository.putEvent(event("once", { occurrences: [{ recurrenceId: "2031-05-16", attendees: ["reader"] }] }));
  await repository.putEvent(event("external", { calendar: "mirror" }));
  const events = t.mock.method(repository, "event"), calendars = t.mock.method(repository, "calendar");
  let shared = true;
  const batches: string[][] = [];
  const authorization: Pick<Authorization, "register" | "reach"> = {
    register() {},
    async reach(_context, type, placements) {
      batches.push([type, ...placements.keys()]);
      const allowed = new Map<string, Reach>();
      for (const [id, placement] of placements) {
        const role = type === CALENDAR ? (shared ? "viewer" : undefined) : placement.boundary?.role;
        if (role) allowed.set(id, { role, owner: false, capabilities: { canRead: id !== "denied" } as Reach["capabilities"] });
      }
      return allowed;
    },
  };
  const access = calendarAccess(repository, authorization as Authorization, async () => undefined, async () => true);
  const source = calendarKnowledge(registry, repository, createTimeService(), access, async () => true);
  const admissions: unknown[][] = [];
  registry.admitRead = async (id, input, _context, mode) => {
    admissions.push([id, input.event, mode]);
    return input.event !== "once";
  };
  const ref = (id: string) => ({ workspace, type: EVENT, id });
  const refs = ["open", "denied", "private", "guest", "once", "external", "missing", "open"].map(ref);
  const result = await source.readableRevisions(context, [...refs, { ...ref("other"), workspace: "other" },
    { ...ref("remote"), source: { connection: "outside", id: "42" } }], "candidate");
  assert.deepEqual(result, ["1", undefined, undefined, "2", undefined, undefined, undefined, "1", undefined, undefined]);
  assert.equal(events.mock.callCount(), 7);
  assert.equal(calendars.mock.callCount(), 2);
  assert.deepEqual(batches, [[CALENDAR, "work"], [EVENT, "open", "denied", "private", "guest", "once"]]);
  assert.deepEqual(admissions, ["open", "guest", "once", "open"].map(id => ["calendar.event.get", id, "candidate"]));

  shared = false;
  admissions.length = 0;
  await repository.putEvent(event("guest", { attendees: ["reader"], version: 3 }));
  assert.deepEqual(await source.readableRevisions(context, refs), [undefined, undefined, undefined, "3", undefined, undefined, undefined, undefined]);
  assert.deepEqual(admissions, [["calendar.event.get", "guest", undefined]]);
  await repository.putEvent(event("guest", { version: 4 }));
  assert.deepEqual(await source.readableRevisions(context, [ref("guest")]), [undefined]);
});
