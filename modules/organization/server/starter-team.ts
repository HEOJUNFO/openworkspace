import type { ExecutionContext } from "@open-workspace/core/context";
import { isWorkspaceError, WorkspaceError } from "@open-workspace/core/errors";
import { mentionHoldCapabilities, type PendingMentions } from "@open-workspace/core/mention";
import { isStarterTeamMember } from "@open-workspace/core/organization";
import {
  starterTeamScenario, type StarterPackAppliedResources, type StarterPackDefinition, type StarterPackLanguage, type StarterPackTeam,
} from "@open-workspace/core/starter-packs";
import type { Authorization } from "@open-workspace/server-core/authorization";
import type { CapabilityRegistry } from "@open-workspace/server-core/capabilities";
import type { AccountProvisioning } from "@open-workspace/server-core/scim";
import type { OrganizationRepository } from "./repository.ts";
import type { SeatManagement } from "./seats.ts";

interface TeamOptions {
  seats: SeatManagement;
  repository: OrganizationRepository;
  provisioning: () => AccountProvisioning | undefined;
  localChat: (workspace: string) => Promise<boolean>;
  registry: () => CapabilityRegistry | undefined;
  authorization: () => Authorization | undefined;
}

const source = "starter-team";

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
    resources: StarterPackAppliedResources, now: number, save: (store?: OrganizationRepository) => Promise<void>, check: () => Promise<void>) {
    const api = registry();
    const provision = provisioning();
    if (!api || !provision?.createSamplePeople || !await available(context)) {
      throw new WorkspaceError("forbidden", "A sample team needs a private organization with just you and built-in Chat.");
    }
    const { workspace } = context;
    const call = async <T>(id: string, input: object, who = context) => await api.execute(id, input, who) as T;
    const story = starterTeamScenario(pack, locale);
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
      await seats.assertSeatAvailable(store, workspace, profiles.length);
      for (const person of profiles) {
        await store.putMember(workspace, person.id, "member", "active", source, now);
        await store.updateMemberProfile(workspace, person.id, { title: person.title });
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

    const conversation = async (kind: "space" | "group" | "direct", indices: number[]) => {
      const { id } = await call<{ id: string }>("chat.conversation.create", {
        kind, people: indices.map(i => people[i].id),
        ...(kind === "space" ? { name: title + " · " + marker, description: question, discoverable: false } : {}),
      });
      if (kind === "space") team.spaceId = id;
      else if (kind === "group") team.groupId = id;
      else team.directIds.push(id);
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
    const post = async (room: string, index: number, text: string, ...kinds: ("sheet" | "doc" | "slide")[]) => {
      const links = kinds.map(kind => {
        const id = file(kind);
        return { url: "#/file/" + id, ref: { workspace, type: "drive.file", id } };
      });
      await call("chat.message.send", { conversation: room, text, links }, speakers[index]);
    };

    const space = await conversation("space", people.map((_, index) => index));
    const group = await conversation("group", [0, 1, 2]);
    const direct = await conversation("direct", [1]);
    const follow = await conversation("direct", [2]);
    await post(direct, 1, story.greeting);
    await post(direct, 1, story.evidence, "doc");
    await post(follow, 2, story.spreadsheet, "sheet");
    await post(group, 1, story.slides, "slide");
    for (const message of story.group) await post(group, message.speaker, message.text);

    if (capabilities.has("calendar.event.create")) {
      const hour = 60 * 60 * 1000;
      const nextHour = Math.ceil((now + 15 * 60 * 1000) / hour) * hour;
      for (const [i, meeting] of story.meetings.entries()) {
        const start = nextHour + i * 24 * hour;
        const event = await call<{ id: string }>("calendar.event.create", {
          title: title + " · " + meeting.title + " (" + marker + ")",
          description: meeting.description, attendees: team.memberIds,
          attachments: resources.sampleFileIds.map(id => ({ type: "drive.file", id })),
          time: { kind: "instant", start: new Date(start).toISOString(), end: new Date(start + hour / 2).toISOString() },
          visibility: "private", busy: false, writeToExternal: false,
        });
        team.eventIds.push(event.id);
        await save();
      }
    }
    if (capabilities.has("projects.project.create")) {
      const project = await call<{ id: string; scheduleId?: string }>("projects.project.create", {
        title: title + " · " + marker, summary: story.summary,
        participants: profiles.map(person => ({ userId: person.id, role: "contributor", responsibility: person.title })),
        bindings: [
          { resource: { workspace, type: "chat.conversation", id: space }, bindingRole: "chat_space" },
          ...resources.sampleFileIds.map(id => ({ resource: { workspace, type: "drive.file", id }, bindingRole: "supporting" })),
          ...team.eventIds.map(id => ({ resource: { workspace, type: "calendar.event", id }, bindingRole: "meeting" })),
        ],
      });
      team.projectId = project.id;
      await save();
      // Keep the work on the project's own schedule so it archives with the project.
      if (project.scheduleId && capabilities.has("todos.item.create") && capabilities.has("todos.item.complete")) {
        for (const [i, step] of story.steps.entries()) {
          const task = await call<{ id: string }>("todos.item.create", {
            list: project.scheduleId, title: title + " · " + step.title, notes: step.notes,
            ...(i ? { due: new Date(now + i * 86_400_000).toISOString().slice(0, 10) } : {}),
            ...(i === 2 ? { projectAssignee: people[1].id } : {}),
          });
          if (!i) await call("todos.item.complete", { item: task.id });
        }
      }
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
    for (const message of story.discussion) await post(space, message.speaker, message.text, ...message.files ?? []);
  }

  async function remove(context: ExecutionContext, team: StarterPackTeam, appliedAt: number, fileIds: string[]) {
    const api = registry();
    if (!api) throw new WorkspaceError("unavailable", "The sample team services are unavailable.");
    const run = async (id: string, input: object, who = context) => {
      try {
        return await api.execute(id, input, who);
      } catch (error) {
        if (!isWorkspaceError(error) || error.code !== "not_found") throw error;
      }
    };
    if (team.projectId) {
      const input = { projectId: team.projectId };
      const project = await run("projects.project.get", input) as { state: string } | undefined;
      if (project?.state === "active") await run("projects.project.archive", input);
    }
    if (team.flowId) await run("automation.flow.delete", { id: team.flowId });
    for (const event of team.eventIds) await run("calendar.event.delete", { event });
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
      const rooms = [team.spaceId, team.groupId, ...team.directIds];
      const ids: string[] = [];
      let before: string | undefined;
      do {
        const page = await run("notifications.notification.list", {
          sources: [{ app: "chat", category: "message" }, { app: "office", category: "mention" }],
          limit: 100, since: appliedAt, ...(before ? { before } : {}),
        }) as { next?: string; notifications: { id: string; actor?: { id: string }; resource?: { type: string; id: string } }[] } | undefined;
        for (const notice of page?.notifications ?? []) {
          if (!notice.actor || !unclaimed.has(notice.actor.id)) continue;
          const ref = notice.resource;
          if (ref?.type === "chat.conversation" && rooms.includes(ref.id)) ids.push(notice.id);
          if (ref?.type === "drive.file" && fileIds.includes(ref.id)) ids.push(notice.id);
        }
        before = page?.next;
      } while (before);
      if (ids.length) await run("notifications.notification.remove", { ids });
    }
    for (const conversation of team.directIds) {
      const people = await run("chat.member.list", { conversation }) as { id: string }[] | undefined;
      if (people?.some(person => person.id !== context.actor.id && !unclaimed.has(person.id))) continue;
      await run("chat.conversation.clear", { conversation, hide: true });
    }
    if (team.groupId) await run("chat.conversation.leave", { conversation: team.groupId });
    if (team.spaceId) await run("chat.conversation.leave", { conversation: team.spaceId });
    for (const userId of unclaimed) await run("organization.member.remove", { userId, onlyIfUnclaimed: true });
  }

  async function checkCapacity(workspace: string, pack: StarterPackDefinition, locale: StarterPackLanguage) {
    await seats.assertSeatAvailable(repository, workspace, starterTeamScenario(pack, locale).people.length);
  }

  return { available, checkCapacity, start, remove };
}
