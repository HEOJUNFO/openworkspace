import { APPROVAL_REQUEST_RESOURCE, type ApprovalRequestDetail, type ApprovalTemplateView } from "@open-workspace/core/approvals";
import type { ExecutionContext } from "@open-workspace/core/context";
import type { Desk } from "@open-workspace/core/desk";
import { isWorkspaceError, WorkspaceError } from "@open-workspace/core/errors";
import { mentionHoldCapabilities, type PendingMentions } from "@open-workspace/core/mention";
import { isStarterTeamMember } from "@open-workspace/core/organization";
import {
  starterTeamScenario, type StarterPackAppliedResources, type StarterPackDefinition, type StarterPackLanguage, type StarterPackTeam,
  type StarterTeamRequest,
} from "@open-workspace/core/starter-packs";
import { addDays, calendarDays, weekDayOf } from "@open-workspace/intl/time";
import type { Authorization } from "@open-workspace/server-core/authorization";
import type { CapabilityRegistry } from "@open-workspace/server-core/capabilities";
import type { AccountProvisioning } from "@open-workspace/server-core/scim";
import type { OrganizationRepository } from "./repository.ts";
import type { SeatManagement } from "./seats.ts";
import { starterWeek } from "./starter-week.ts";

interface TeamOptions {
  seats: SeatManagement;
  repository: OrganizationRepository;
  provisioning: () => AccountProvisioning | undefined;
  localChat: (workspace: string) => Promise<boolean>;
  registry: () => CapabilityRegistry | undefined;
  authorization: () => Authorization | undefined;
}

const source = "starter-team";
/** As many decisions as the Workbench shows side by side. */
const ASKED = 4;

// Callers supply only freshly provisioned sample identities or verified members of this installation.
// No administrator scopes, credentials or delegated permissions carry over.
function sampleContext(context: ExecutionContext, person: { id: string; name: string }): ExecutionContext {
  return {
    workspace: context.workspace, requestId: context.requestId, channel: context.channel,
    actor: { kind: "person", id: person.id, name: person.name },
    scopes: ["read", "write"], role: "member", localization: context.localization,
  };
}

async function onlyMember(store: OrganizationRepository, context: ExecutionContext) {
  const members = await store.memberPage(context.workspace, { activeOnly: true, limit: 2 });
  return members.length === 1 && members[0].userId === context.actor.id;
}

// The administrator chooses the pack and language. All participants, messages and recipients
// come from the built-in case. No address, user id or conversation id is accepted from the client.
export function starterTeams({ repository, provisioning, localChat, registry, authorization, seats }: TeamOptions) {
  async function ready(context: ExecutionContext, ids: string[]) {
    const catalog = await registry()?.catalog(context, ids) ?? [];
    return new Set(catalog.filter(entry => entry.availability.state === "ready").map(entry => entry.id));
  }

  async function available(context: ExecutionContext) {
    if (context.actor.kind !== "person" || context.actor.agent || context.delegation || context.channel !== "http") return false;
    if (!provisioning()?.createSamplePeople || !await localChat(context.workspace)) return false;
    if (await provisioning()?.hasActiveScimConnection?.(context.workspace)) return false;
    const required = ["office.document.create", "chat.conversation.create", "chat.member.list", "chat.message.send"];
    const enabled = await ready(context, required);
    return required.every(id => enabled.has(id)) && await onlyMember(repository, context);
  }

  async function start(context: ExecutionContext, pack: StarterPackDefinition, locale: StarterPackLanguage,
    resources: StarterPackAppliedResources, now: number, save: (store?: OrganizationRepository) => Promise<void>, check: () => Promise<void>, timeZone?: string) {
    const api = registry();
    const provision = provisioning();
    if (!api || !provision?.createSamplePeople || !await available(context)) {
      throw new WorkspaceError("forbidden", "A sample team needs a private organization with just you and built-in Chat.");
    }
    const { workspace } = context;
    const call = async <T>(id: string, input: object, who = context) => await api.execute(id, input, who) as T;
    const story = starterTeamScenario(pack, locale, context.actor.id);
    const { title, question, marker } = story;
    if (resources.sampleFileIds.length !== pack.samples.length) {
      throw new WorkspaceError("conflict", "Some sample files could not be created. Check for conflicting file names before retrying.");
    }
    const people = await provision.createSamplePeople(story.people.map(person => ({
      name: person.name + " · " + marker, portraitKey: person.id,
    })), now);
    const departments = await repository.departments(workspace);
    const profiles = people.map((person, i) => {
      const profile = story.people[i];
      const department = departments.find(d => resources.departmentIds.includes(d.id) && d.name === profile.department);
      return { ...person, title: profile.title, department };
    });
    const team: StarterPackTeam = {
      locale: locale.tag,
      memberIds: people.map(person => person.id),
      directIds: [],
      eventIds: [],
    };
    resources.team = team;
    await check();
    await repository.atomically(async store => {
      if (!await onlyMember(store, context)) throw new WorkspaceError("conflict", "The team has changed.");
      const asking = new Set(story.requests.map(({ speaker }) => people[speaker].id));
      await seats.assertSeatAvailable(store, workspace, profiles.length);
      for (const person of profiles) {
        await store.putMember(workspace, person.id, "member", "active", source, now);
        await store.updateMemberProfile(workspace, person.id, { title: person.title, ...(asking.has(person.id) && { managerId: context.actor.id }) });
        if (person.department) await store.setMemberDepartments(workspace, person.id, person.department.id, [], now);
      }
      await save(store);
    });

    await seats.notifyThresholdIfNeeded(context, workspace);
    const speakers = people.map(person => sampleContext(context, person));
    const file = (kind: "sheet" | "doc" | "slide") => resources.sampleFileIds[pack.samples.findIndex(sample => sample.kind === kind)];
    // Only grant access to the three files created in this invocation, never to a previous application.
    const capabilities = await ready(context, [
      "office.comment.add", "calendar.event.create", "projects.project.create",
      "todos.item.create", "todos.item.complete", "automation.flow.create",
      "approvals.template.get", "approvals.request.create", "chat.reaction.add",
      "workbench.desk.get", "workbench.desk.update",
    ]);
    const access = authorization();
    if (access) {
      for (const id of resources.sampleFileIds) {
        for (const person of people) {
          await access.grant(context, { workspace, type: "drive.file", id }, { kind: "user", id: person.id }, "editor");
        }
      }
    }
    // Use Office's anchors and delivery rules so Drive opens the actual discussion.
    if (capabilities.has("office.comment.add")) {
      for (const note of story.comments) {
        const anchor = note.kind === "doc" ? { quote: note.quote } : { cell: note.cell };
        await call("office.comment.add", {
          id: file(note.kind), ...anchor, text: "@reviewer " + note.text,
          mentions: [{ person: context.actor.id, replace: "@reviewer" }],
        }, speakers[note.speaker]);
      }
    }

    const conversation = async (kind: "space" | "group" | "direct", indices: number[], room?: { name: string; description?: string }) => {
      const { id } = await call<{ id: string }>("chat.conversation.create", {
        kind, people: indices.map(i => people[i].id), ...(room && { ...room, discoverable: false }),
      });
      if (kind === "direct") team.directIds.push(id);
      else if (kind === "group") team.groupId = id;
      else if (team.spaceId) team.roomId = id;
      else team.spaceId = id;
      await save();
      const joined = await call<{ id: string }[]>("chat.member.list", { conversation: id });
      for (const index of indices) {
        if (joined.some(person => person.id === people[index].id)) continue;
        const invitations = await call<{ id: string; conversation: string }[]>("chat.invitation.list", {}, speakers[index]);
        const invitation = invitations.find(item => item.conversation === id);
        if (invitation) await call("chat.invitation.respond", { invitation: invitation.id, accept: true }, speakers[index]);
      }
      return id;
    };
    const post = async (room: string, index: number, text: string, kinds: readonly ("sheet" | "doc" | "slide")[] = []) => {
      const links = kinds.map(kind => {
        const id = file(kind);
        return { url: "#/file/" + id, ref: { workspace, type: "drive.file", id } };
      });
      return call<{ id: string }>("chat.message.send", { conversation: room, text, links }, speakers[index]);
    };

    const zone = timeZone ?? context.localization?.timeZone ?? "UTC";
    const { today } = calendarDays(zone, now);
    const week = starterWeek(story, now, zone);
    const visit = week.day(story.visit.day);

    /** Something for the administrator to decide, sent in as anyone would, on a form the pack has just brought. */
    const templates = new Map<string, ApprovalTemplateView>();
    const ask = async ({ speaker, title, kind = title, reason, amount, vendor, quantity }: StarterTeamRequest, form: StarterTeamRequest["forms"][number]) => {
      const { id, formSchema } = templates.get(form)!;
      const option = (field: string, index: number) => formSchema.fields.find(({ id }) => id === field)?.options?.[index];
      // Wednesday and Thursday of next week.
      const from = addDays(today, 10 - weekDayOf(today));
      const to = addDays(from, 1);
      const formValues = {
        "expense-claim": { title, currency: "USD", items: [{ description: title, category: kind, date: today, amount }], notes: reason },
        "purchase-request": { vendor, category: option("category", 1), currency: "USD", items: [{ item: title, quantity, subtotal: amount }], justification: reason },
        "business-trip": { destination: story.visit.title, startDate: visit, endDate: visit, currency: "USD", estimatedCost: amount, purpose: reason },
        "contract-review": { counterparty: vendor, contractType: option("contractType", 4), currency: "USD", contractValue: amount, effectiveDate: from, summary: reason },
        "leave-request": { leaveType: option("leaveType", 0), startDate: from, endDate: to, days: 2, reason },
      }[form];
      const request = await call<{ id: string }>("approvals.request.create", { templateId: id, title, formValues }, speakers[speaker]);
      (team.requestIds ??= []).push(request.id);
      await save();
    };

    // Before the conversations: each request also writes to the administrator in Chat, and what people say belongs on top.
    if (capabilities.has("approvals.request.create") && capabilities.has("approvals.template.get")) {
      for (const id of resources.approvalTemplateIds) {
        const { template } = await call<{ template: ApprovalTemplateView }>("approvals.template.get", { id });
        // A pack applied again names its copies "expense-claim-2".
        const slug = /^[a-z]+(?:-[a-z]+)*/.exec(template.slug ?? "")?.[0];
        if (slug && !templates.has(slug)) templates.set(slug, template);
      }
      const asked = story.requests.flatMap(request => {
        const form = request.forms.find(slug => templates.has(slug));
        return form ? [{ request, form }] : [];
      }).slice(0, ASKED);
      // The last to arrive is read first, and that is the largest one.
      for (const { request, form } of asked.reverse()) await ask(request, form);
    }

    const space = await conversation("space", people.map((_, index) => index), { name: title + " · " + marker, description: question });
    const group = await conversation("group", [0, 1, 2]);
    const direct = await conversation("direct", [1]);
    const follow = await conversation("direct", [2]);
    const room = await conversation("space", story.room.people, { name: story.room.name });
    await post(group, 1, story.slides, ["slide"]);
    for (const message of story.group) await post(group, message.speaker, message.text);
    if (team.requestIds) for (const note of story.notes) await post(await conversation("direct", [note.speaker]), note.speaker, note.text);
    await post(follow, 2, story.spreadsheet, ["sheet"]);
    await post(direct, 1, story.greeting, ["doc"]);
    await post(direct, 1, story.evidence);
    for (const { speaker, text, reactions = [] } of story.room.messages) {
      const message = await post(room, speaker, text);
      if (capabilities.has("chat.reaction.add")) {
        for (const { speaker, emoji } of reactions) await call("chat.reaction.add", { conversation: room, message: message.id, emoji }, speakers[speaker]);
      }
    }

    const hidden = { visibility: "private", busy: false, writeToExternal: false };
    const meet = async (event: { title: string; attendees: string[]; time: object; recurrence?: string; color?: string; description?: string; attachments?: object[] }) => {
      const { id } = await call<{ id: string }>("calendar.event.create", { ...hidden, ...event });
      team.eventIds.push(id);
      await save();
    };
    if (capabilities.has("calendar.event.create")) {
      for (const { title: name, description, time } of week.meetings) {
        await meet({
          title: name, description: title + "\n" + description, time, attendees: team.memberIds,
          attachments: resources.sampleFileIds.map(id => ({ type: "drive.file", id })),
        });
      }
    }
    const plan = (milestones: { title: string; days: number; done?: boolean }[], second?: string) => ({
      milestones: milestones.map(({ title, days, done = false }, i) => ({ id: "m" + (i + 1), title, date: i === 1 && second || addDays(today, days), done, taskIds: [] })),
      dependencies: [],
    });
    // Keep the work on the project's own schedule so it archives with the project.
    const schedule = async (list: string | undefined, steps: { title: string; notes?: string; days?: number; assignee?: number; done?: boolean }[]) => {
      if (!list || !capabilities.has("todos.item.create") || !capabilities.has("todos.item.complete")) return;
      for (const step of steps) {
        const task = await call<{ id: string }>("todos.item.create", {
          list, title: step.title, notes: step.notes,
          ...(step.days !== undefined && { due: addDays(today, step.days) }),
          ...(step.assignee && { projectAssignee: people[step.assignee].id }),
        });
        if (step.done) await call("todos.item.complete", { item: task.id });
      }
    };
    if (capabilities.has("projects.project.create")) {
      const project = await call<{ id: string; scheduleId?: string }>("projects.project.create", {
        title, summary: story.summary,
        participants: profiles.map(person => ({ userId: person.id, role: "contributor", responsibility: person.title })),
        bindings: [
          { resource: { workspace, type: "chat.conversation", id: space }, bindingRole: "chat_space" },
          ...resources.sampleFileIds.map(id => ({ resource: { workspace, type: "drive.file", id }, bindingRole: "supporting" })),
          ...team.eventIds.map(id => ({ resource: { workspace, type: "calendar.event", id }, bindingRole: "meeting" })),
        ],
        // The second point of the case is its second meeting.
        plan: plan(story.milestones, week.day(1)),
      });
      team.projectId = project.id;
      await save();
      await schedule(project.scheduleId, story.steps);
      // Led by others: someone who opens the workspace also has a part in work that is not their own.
      for (const { title, owner, people: who, milestones, steps } of story.projects) {
        const other = await call<{ id: string; scheduleId?: string }>("projects.project.create", {
          title, plan: plan(milestones),
          participants: [{ userId: context.actor.id, role: "decider" }, ...who.map(i => ({ userId: people[i].id, role: "contributor", responsibility: profiles[i].title }))],
        }, speakers[owner]);
        (team.projectIds ??= []).push(other.id);
        await save();
        await schedule(other.scheduleId, steps);
      }
    }
    // The other meetings of these days, around the two of the case and on no other's hour.
    if (capabilities.has("calendar.event.create")) {
      const attendees = (who: number[]) => who.map(i => people[i].id);
      await meet({
        title: story.standUp, attendees: attendees([0, 1, 2, 3]),
        time: { kind: "zoned", start: week.standUpFrom + "T09:30:00", end: week.standUpFrom + "T09:45:00", timeZone: zone },
        recurrence: "FREQ=WEEKLY;BYDAY=MO,TU,WE,TH,FR;COUNT=20",
      });
      await meet({ title: story.visit.title, attendees: attendees(story.visit.people), time: { kind: "allDay", start: visit, end: addDays(visit, 1) } });
      for (const { title, people: who, color, time } of week.events) await meet({ title, color, time, attendees: attendees(who) });
    }
    if (capabilities.has("automation.flow.create")) {
      const flow = await call<{ id: string }>("automation.flow.create", { definition: {
        document: { dsl: "1.0.0", namespace: "default", name: "review-" + pack.id, version: "1.0.0",
          title: story.workflow },
        do: [
          { memo: { call: "office.doc.read:1@default", with: { id: file("doc") } } },
          { totals: { call: "office.sheet.read:1@default", with: { id: file("sheet"), range: pack.review ? "E8:H8" : "F11:H11" } } },
          { slides: { call: "office.slide.read:1@default", with: { id: file("slide") } } },
        ],
      } });
      team.flowId = flow.id;
      await save();
    }
    // The desk of a sample stands on a picture, to show that it can. Everyone else's begins on the quiet ground.
    if (capabilities.has("workbench.desk.update") && capabilities.has("workbench.desk.get")) {
      const desk = await call<Desk>("workbench.desk.get", {});
      if (desk.isDefault) {
        team.deskVersion = (await call<Desk>("workbench.desk.update", { widgets: desk.widgets, backdrop: "alps", expectedVersion: desk.version })).version;
        await save();
      }
    }
    for (const message of story.discussion) await post(space, message.speaker, message.text, message.files);
  }

  async function remove(context: ExecutionContext, team: StarterPackTeam, appliedAt: number, fileIds: string[]) {
    const api = registry();
    if (!api) throw new WorkspaceError("unavailable", "The sample team services are unavailable.");
    const run = async (id: string, input: object, who = context) => {
      try {
        return await api.execute(id, input, who);
      } catch (error) {
        // What is gone needs no removing, and an app that has been turned off since must not keep the sample here.
        if (!isWorkspaceError(error) || !["not_found", "not_enabled"].includes(error.code)) throw error;
      }
    };
    /** Someone of the sample still acts for themself. Whoever took an account over keeps what is theirs. */
    const asSample = async (id: string) => {
      const member = await repository.member(context.workspace, id);
      return member && isStarterTeamMember(member) ? sampleContext(context, { id, name: member.name }) : undefined;
    };
    for (const projectId of [team.projectId, ...team.projectIds ?? []]) {
      if (!projectId) continue;
      const input = { projectId };
      const project = await run("projects.project.get", input) as { state: string; ownerId: string } | undefined;
      if (project?.state !== "active") continue;
      // The administrator takes part in each and may put it away for a colleague who was removed before the sample.
      const alone = project.ownerId === context.actor.id || !await repository.member(context.workspace, project.ownerId);
      const owner = alone ? context : await asSample(project.ownerId);
      // Whoever may no longer decide on a project leaves it as it is, and the rest of the sample still goes.
      if (owner) await run("projects.project.archive", input, owner).catch(error => {
        if (!isWorkspaceError(error) || error.code !== "forbidden") throw error;
      });
    }
    if (team.flowId) await run("automation.flow.delete", { id: team.flowId });
    const requesters = new Set<string>();
    for (const id of team.requestIds ?? []) {
      const request = await run("approvals.request.get", { id }) as ApprovalRequestDetail | undefined;
      if (!request) continue;
      requesters.add(request.requesterId);
      // What was decided stays in the records, like every other decision.
      const requester = ["pending", "returned"].includes(request.status) && await asSample(request.requesterId);
      if (requester) await run("approvals.request.withdraw", { id }, requester);
    }
    for (const event of team.eventIds) await run("calendar.event.delete", { event });
    // A desk arranged since then is the person's own and stays.
    if (team.deskVersion !== undefined && (await ready(context, ["workbench.desk.get"])).size) {
      const desk = await run("workbench.desk.get", {}) as Desk;
      if (desk.version === team.deskVersion) await run("workbench.desk.restore", { version: 0, expectedVersion: desk.version });
    }
    const { pending, undo } = mentionHoldCapabilities;
    const unclaimed = new Set((await repository.members(context.workspace, team.memberIds))
      .filter(isStarterTeamMember).map(member => member.userId));
    const notices = await ready(context, ["notifications.notification.list", "notifications.notification.remove", pending, undo]);
    // The administrator may remove the pack while Office mentions are still in their undo window.
    // Cancel those first, then clean up any that were already delivered.
    if (notices.has(pending) && notices.has(undo)) {
      for (const userId of team.memberIds) {
        const member = await repository.member(context.workspace, userId);
        if (!member || !isStarterTeamMember(member) || member.state !== "active") continue;
        const speaker = sampleContext(context, { id: userId, name: member.name });
        const held = await run(pending, {}, speaker) as PendingMentions | undefined;
        for (const mention of held?.mentions ?? []) {
          if (mention.app !== "office" || mention.person.id !== context.actor.id) continue;
          if (mention.resource?.type !== "drive.file" || !fileIds.includes(mention.resource.id)) continue;
          await run(undo, { mention: mention.id }, speaker);
        }
      }
    }
    if (notices.has("notifications.notification.list") && notices.has("notifications.notification.remove")) {
      // A real person might have joined a demo room later. Leave their notifications alone.
      const rooms = [team.spaceId, team.roomId, team.groupId, ...team.directIds];
      const ids: string[] = [];
      let before: string | undefined;
      do {
        const page = await run("notifications.notification.list", {
          sources: [{ app: "chat", category: "message" }, { app: "office", category: "mention" }, { app: "approvals", category: "approval" }],
          limit: 100, since: appliedAt, ...(before ? { before } : {}),
        }) as { next?: string; notifications: { id: string; actor?: { id: string }; resource?: { type: string; id: string } }[] } | undefined;
        for (const notice of page?.notifications ?? []) {
          if (!notice.actor || !unclaimed.has(notice.actor.id)) continue;
          const ref = notice.resource;
          if (ref?.type === "chat.conversation" && rooms.includes(ref.id)) ids.push(notice.id);
          if (ref?.type === "drive.file" && fileIds.includes(ref.id)) ids.push(notice.id);
          if (ref?.type === APPROVAL_REQUEST_RESOURCE && team.requestIds?.includes(ref.id)) ids.push(notice.id);
        }
        before = page?.next;
      } while (before);
      if (ids.length) await run("notifications.notification.remove", { ids });
    }
    // A request writes to its approver in Chat, in a conversation of its own when there was none.
    const direct = requesters.size ? await run("chat.conversation.list", { kind: "direct" }) as { id: string }[] | undefined ?? [] : [];
    for (const conversation of new Set([...team.directIds, ...direct.map(({ id }) => id)])) {
      const people = await run("chat.member.list", { conversation }) as { id: string }[] | undefined;
      const others = people?.filter(({ id }) => id !== context.actor.id) ?? [];
      if (others.some(({ id }) => !unclaimed.has(id)) || !team.directIds.includes(conversation) && !others.some(({ id }) => requesters.has(id))) continue;
      await run("chat.conversation.clear", { conversation, hide: true });
    }
    if (team.groupId) await run("chat.conversation.leave", { conversation: team.groupId });
    for (const conversation of [team.roomId, team.spaceId]) if (conversation) await run("chat.conversation.leave", { conversation });
    for (const userId of unclaimed) await run("organization.member.remove", { userId, onlyIfUnclaimed: true });
  }

  async function checkCapacity(workspace: string, pack: StarterPackDefinition, locale: StarterPackLanguage) {
    await seats.assertSeatAvailable(repository, workspace, starterTeamScenario(pack, locale).people.length);
  }

  return { available, checkCapacity, start, remove };
}
