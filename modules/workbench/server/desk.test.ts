import assert from "node:assert/strict";
import test from "node:test";
import type { ExecutionContext } from "@open-workspace/core/context";
import { deskBackdrops, MAX_DESK_PICTURE_BYTES, MAX_DESK_WIDGETS, widgetSizes, type Desk, type WidgetDeclaration } from "@open-workspace/core/desk";
import type { WorkspaceError } from "@open-workspace/core/errors";
import type { UploadPlace } from "@open-workspace/core/file-sending";
import type { WorkspaceFile } from "@open-workspace/core/files";
import { memoryConfig } from "@open-workspace/server-core/config/memory";
import { organizationSettings } from "@open-workspace/server-core/config/platform";
import { sealedSecrets } from "@open-workspace/server-core/config/secrets";
import { createConfiguration } from "@open-workspace/server-core/config/service";
import type { Caller } from "@open-workspace/server-core/documents";
import { deskCapabilities, deskChanged, deskSetting, defaultDesk } from "./desk.ts";
import { deskTemplates } from "./desk-templates.ts";
import { productLocalization } from "@open-workspace/server-core/localization";

const ada: ExecutionContext = {
  workspace: "acme", role: "member", actor: { id: "ada", kind: "person", name: "Ada" }, scopes: ["read", "write"], channel: "http", requestId: "one",
};
const rhythm: WidgetDeclaration = { id: "workbench.rhythm", label: "Work rhythm", description: "Twelve weeks.", general: true, sizes: ["small", "medium"], first: "medium" };
const agenda: WidgetDeclaration = { id: "calendar.agenda", label: "Calendar", description: "The day.", sizes: ["icon", "small", "medium", "large", "xlarge"], first: "small" };

/** Drive as far as the desk meets it: Ada's files, and one she may open but not download. */
function drive() {
  const file = (id: string, more: Partial<WorkspaceFile> = {}): WorkspaceFile =>
    ({ id, name: id, kind: "upload", parentId: null, createdAt: 5, modifiedAt: 5, mediaType: "image/jpeg", size: 1000, ...more });
  const files = new Map([
    file("hill", { savedAt: 9 }), file("film", { mediaType: "video/mp4" }), file("vector", { mediaType: "image/svg+xml" }), file("huge", { size: MAX_DESK_PICTURE_BYTES + 1 }),
    file("closed", { protected: true }), file("lent"), file("drawing", { kind: "image", mediaType: undefined }),
  ].map(entry => [entry.id, entry]));
  const folders: unknown[] = [];
  return {
    files, folders,
    documents: {
      find: async ({ user }: Caller, id: string) => user === "ada" ? files.get(id) : undefined,
      allowed: async (_caller: Caller, id: string, action: string) => !(id === "lent" && action === "download"),
      uploadFolder: async ({ user }: Caller, place: UploadPlace) => { folders.push({ user, ...place }); return { ...place, folder: "folder" }; },
    },
  };
}

function fixture() {
  const { documents, files, folders } = drive();
  const repository = memoryConfig();
  const published: { type: string; data: unknown; subject?: string; actor: string }[] = [];
  const configuration = createConfiguration({
    definitions: [deskSetting, ...organizationSettings], repository, secrets: sealedSecrets(repository, Buffer.alloc(32)), deployment: { values: new Map(), unknown: [] },
  });
  const server = (widgets: { module: string; widget: WidgetDeclaration }[]) => {
    const capabilities = deskCapabilities({
      configuration, widgets, documents,
      events: { publish: async (context, type, data, about) => { published.push({ type, data, subject: about?.subject, actor: context.actor.id }); return undefined as never; } },
    });
    return (verb: "get" | "update" | "restore" | "prepare", input: object = {}, context = ada) =>
      capabilities.find(({ definition }) => definition.id === (verb === "prepare" ? "workbench.upload.prepare" : "workbench.desk." + verb))!.run(input as Record<string, unknown>, context) as Promise<Desk>;
  };
  const both = [{ module: "workbench", widget: rhythm }, { module: "calendar", widget: agenda }];
  return { call: server(both), server, both, published, configuration, files, folders };
}
/** Of the default desk, what this server has. */
const start = defaultDesk.filter(({ widget }) => widget === "calendar.agenda");
const refused = (code: string, pattern?: RegExp) => (error: WorkspaceError) => error.code === code && (!pattern || pattern.test(error.message));

test("everyone begins with the default desk and sees what can be added", async () => {
  const { call, published } = fixture();
  const { templates, ...desk } = await call("get");
  assert.deepEqual(desk, { widgets: start, version: 0, isDefault: true, backdrop: "calm", glass: true, available: [rhythm, agenda] });
  assert.deepEqual(templates[0].widgets, start);
  assert.ok(templates.every(({ widgets }) => widgets.length && widgets.every(({ widget }) => widget === "calendar.agenda")), "a template offers only what this server has");
  assert.deepEqual(published, []);
});

test("an arrangement keeps its order and sizes, and tells the person's other pages", async () => {
  const { call, published } = fixture();
  const widgets = [{ widget: "calendar.agenda", size: "large" }, { widget: "workbench.rhythm", size: "small" }];
  const saved = await call("update", { widgets, expectedVersion: 0 });
  assert.deepEqual([saved.widgets, saved.version, saved.isDefault], [widgets, 1, false]);
  assert.deepEqual(await call("get"), saved);
  assert.deepEqual(published, [{ type: deskChanged.type, data: { version: 1 }, subject: "ada", actor: "ada" }]);
  // The same call again, as a program repeats one whose answer it lost, changes and tells nothing.
  assert.deepEqual(await call("update", { widgets, expectedVersion: 0 }), saved);
  assert.equal(published.length, 1);
});

test("arranging the default desk as it is makes it the person's own", async () => {
  const { call } = fixture();
  const saved = await call("update", { widgets: start, expectedVersion: 0 });
  assert.deepEqual([saved.version, saved.isDefault], [1, false]);
});

test("a window that read an older desk is refused with the current version", async () => {
  const { call } = fixture();
  await call("update", { widgets: [{ widget: "calendar.agenda", size: "small" }], expectedVersion: 0 });
  await assert.rejects(call("update", { widgets: [], expectedVersion: 0 }), (error: WorkspaceError) => {
    assert.equal(error.code, "conflict");
    assert.deepEqual(error.toBody().detail, { version: 1 });
    assert.deepEqual(error.toBody().hintCapabilities, ["workbench.desk.get"]);
    return true;
  });
  assert.equal((await call("get")).widgets.length, 1);
});

test("a desk belongs to one person in one organization", async () => {
  const { call } = fixture();
  await call("update", { widgets: [], expectedVersion: 0 });
  assert.equal((await call("get", {}, { ...ada, actor: { id: "grace", kind: "person", name: "Grace" } })).isDefault, true);
  assert.equal((await call("get", {}, { ...ada, workspace: "other" })).isDefault, true);
  const program: ExecutionContext = { ...ada, actor: { id: "robot", kind: "service", name: "Robot" } };
  for (const verb of ["get", "update", "restore"] as const) {
    await assert.rejects(call(verb, { widgets: [], expectedVersion: 0, version: 1 }, program), refused("forbidden"));
  }
});

test("a restore returns to an earlier desk or to the default, and can itself be undone", async () => {
  const { call, published } = fixture();
  const first = [{ widget: "calendar.agenda", size: "small" }];
  await call("update", { widgets: first, expectedVersion: 0 });
  await call("update", { widgets: [], expectedVersion: 1 });
  const back = await call("restore", { version: 1, expectedVersion: 2 });
  assert.deepEqual([back.widgets, back.version], [first, 3]);
  const cleared = await call("restore", { version: 0, expectedVersion: 3 });
  assert.deepEqual([cleared.widgets, cleared.version, cleared.isDefault], [start, 4, true]);
  assert.deepEqual((await call("restore", { version: 3, expectedVersion: 4 })).widgets, first);
  // The default is itself a version one can go back to.
  assert.equal((await call("restore", { version: 4, expectedVersion: 5 })).isDefault, true);
  assert.deepEqual(published.map(({ data }) => (data as { version: number }).version), [1, 2, 3, 4, 5, 6]);
  await assert.rejects(call("restore", { version: 99, expectedVersion: 6 }), refused("not_found"));
  await assert.rejects(call("restore", { version: 1, expectedVersion: 2 }), refused("conflict"));
});

test("a widget keeps its place while its app is off or gone", async () => {
  const { call, server, both, configuration } = fixture();
  const widgets = [{ widget: "calendar.agenda", size: "large" }, { widget: "workbench.rhythm", size: "small" }];
  await call("update", { widgets, expectedVersion: 0 });
  await configuration.change("workspace.servicesOff", "organization", { organization: "acme" }, { value: ["calendar"], expectedVersion: 0, actor: "ada" });
  const off = await call("get");
  assert.deepEqual([off.widgets, off.available], [widgets, [rhythm]]);
  assert.ok(!off.templates.some(template => template.widgets.some(({ widget }) => widget === "calendar.agenda")), "nor does a template offer it");
  // Moving the others keeps it, on a server that has the module and on one that does not.
  const without = server(both.slice(0, 1));
  const moved = [widgets[1], widgets[0]];
  assert.deepEqual((await without("update", { widgets: moved, expectedVersion: 1 })).widgets, moved);
  await configuration.change("workspace.servicesOff", "organization", { organization: "acme" }, { value: [], expectedVersion: 1, actor: "ada" });
  const again = await call("get");
  assert.deepEqual([again.widgets, again.available], [moved, [rhythm, agenda]]);
  // Once removed it cannot be added where nothing offers it.
  await without("update", { widgets: [widgets[1]], expectedVersion: 2 });
  await assert.rejects(without("update", { widgets, expectedVersion: 3 }), refused("invalid_input", /no widget calendar\.agenda/));
});

test("a size a widget no longer offers becomes the one it is added with", async () => {
  const { call, server } = fixture();
  await call("update", { widgets: [{ widget: "calendar.agenda", size: "xlarge" }], expectedVersion: 0 });
  const later = server([{ module: "calendar", widget: { ...agenda, sizes: ["small", "medium"] } }]);
  assert.deepEqual((await later("get")).widgets, [{ widget: "calendar.agenda", size: "small" }]);
});

test("a desk that is not one is refused", async () => {
  const { call } = fixture();
  const update = (...widgets: unknown[]) => call("update", { widgets, expectedVersion: 0 });
  await assert.rejects(update({ widget: "workbench.rhythm", size: "xlarge" }), refused("invalid_input", /small, medium/));
  await assert.rejects(update({ widget: "workbench.rhythm", size: "huge" }), refused("invalid_input"));
  await assert.rejects(update({ widget: "workbench.rhythm", size: "small" }, { widget: "workbench.rhythm", size: "medium" }), refused("invalid_input", /twice/));
  await assert.rejects(update({ widget: "nothing.here", size: "small" }), refused("invalid_input", /no widget/));
  await assert.rejects(update({ widget: "javascript:alert(1)", size: "small" }), refused("invalid_input"));
  await assert.rejects(update(null), refused("invalid_input"));
  await assert.rejects(update(...Array.from({ length: MAX_DESK_WIDGETS + 1 }, (_, i) => ({ widget: "app.w" + i, size: "small" }))), refused("invalid_input", /at most 40/));
  assert.equal((await call("get")).version, 0);
});

test("a backdrop and its glass stay with the desk through changes, restores and a template taken without one", async () => {
  const { call } = fixture();
  const widgets = [{ widget: "calendar.agenda", size: "small" }];
  assert.equal((await call("update", { widgets, backdrop: "lake", glass: false, expectedVersion: 0 })).backdrop, "lake");
  assert.equal((await call("update", { widgets: [], expectedVersion: 1 })).backdrop, "lake");
  assert.equal((await call("update", { widgets: [], backdrop: "calm", expectedVersion: 2 })).backdrop, "calm");
  const back = await call("restore", { version: 1, expectedVersion: 3 });
  assert.deepEqual([back.widgets, back.backdrop, back.glass], [widgets, "lake", false]);
  assert.equal((await call("update", { widgets, glass: true, expectedVersion: 4 })).glass, true);
  assert.equal((await call("restore", { version: 0, expectedVersion: 5 })).backdrop, "calm");
  await assert.rejects(call("update", { widgets, backdrop: "https://example.com/a.jpg", expectedVersion: 6 }), refused("invalid_input", /backdrop/));
});

test("a desk saved as a list alone, before there were backdrops, is read as it was", async () => {
  const { call, configuration } = fixture();
  const widgets = [{ widget: "calendar.agenda", size: "large" }];
  await configuration.change(deskSetting.key, "user", { organization: "acme", user: JSON.stringify(["acme", "ada"]) }, { value: JSON.stringify(widgets), expectedVersion: 0, actor: "ada" }, ada);
  const desk = await call("get");
  assert.deepEqual([desk.widgets, desk.backdrop, desk.isDefault], [widgets, "calm", false]);
});

test("every template names each widget once, and fills its rows, with a mailbox and a model or without", () => {
  const cells = { icon: 1, small: 4, medium: 8, large: 16, xlarge: 24 };
  assert.equal(new Set(deskTemplates.map(({ id }) => id)).size, deskTemplates.length);
  for (const { id, widgets } of deskTemplates) {
    assert.equal(new Set(widgets.map(({ widget }) => widget)).size, widgets.length, id);
    assert.ok(widgets.every(({ size }) => widgetSizes.includes(size)), id);
    const filled = (rows: typeof widgets) => rows.reduce((sum, { size }) => sum + cells[size], 0) % 12;
    if (id === "quiet") continue;
    assert.equal(filled(widgets), 0, id + " leaves a hole");
    assert.equal(filled(widgets.filter(({ widget }) => !["mail.inbox", "copilot.secretary"].includes(widget))), 0, id + " leaves a hole without a mailbox and a model");
  }
  assert.equal(deskBackdrops[0], "calm");
});

test("a picture comes with frosted glass until it is turned off, which then holds for every picture", async () => {
  const { call } = fixture();
  const chosen = await call("update", { widgets: start, backdrop: "alps", expectedVersion: 0 });
  assert.equal(chosen.glass, true);
  let { version } = await call("update", { widgets: start, glass: false, expectedVersion: chosen.version });
  for (const look of [{ backdrop: "sea" }, { backdrop: "calm" }, { picture: "hill" }]) {
    const next = await call("update", { widgets: start, ...look, expectedVersion: version });
    assert.equal(next.glass, false, JSON.stringify(look));
    version = next.version;
  }
});

test("a picture of one's own is a Drive file the desk names", async () => {
  const { call, files } = fixture();
  const saved = await call("update", { widgets: start, picture: "hill", expectedVersion: 0 });
  assert.deepEqual([saved.backdrop, saved.picture, saved.pictureVersion, saved.glass], ["own", "hill", 9, true]);
  // It stays at hand while the desk stands on something else, and is taken again without naming it.
  const other = await call("update", { widgets: start, backdrop: "lake", expectedVersion: saved.version });
  assert.deepEqual([other.backdrop, other.picture], ["lake", "hill"]);
  const again = await call("update", { widgets: start, backdrop: "own", expectedVersion: other.version });
  assert.deepEqual([again.backdrop, again.picture], ["own", "hill"]);
  // Changed in Drive, it has another version. Moved to Trash, it has none, and the desk can still be arranged.
  files.set("hill", { ...files.get("hill")!, savedAt: 12 });
  assert.equal((await call("get")).pictureVersion, 12);
  files.delete("hill");
  const gone = await call("get");
  assert.deepEqual([gone.backdrop, gone.picture, "pictureVersion" in gone], ["own", "hill", false]);
  await call("update", { widgets: [{ widget: "workbench.rhythm", size: "small" }], expectedVersion: gone.version });
});

test("a picture the page could not show is refused when it is chosen", async () => {
  const { call } = fixture();
  const choose = (picture: string, context = ada) => call("update", { widgets: start, picture, expectedVersion: 0 }, context);
  await assert.rejects(call("update", { widgets: start, backdrop: "own", expectedVersion: 0 }), refused("invalid_input", /needs picture/));
  for (const id of ["film", "vector", "drawing", "closed"]) await assert.rejects(choose(id), refused("invalid_input", /JPEG, PNG or WebP/), id);
  await assert.rejects(choose("huge"), refused("invalid_input", /16 MB/));
  await assert.rejects(choose("lent"), refused("forbidden"));
  await assert.rejects(choose("nothing"), refused("not_found"));
  await assert.rejects(choose("hill", { ...ada, actor: { id: "bob", kind: "person", name: "Bob" } }), refused("not_found"), "a file of someone else");
});

test("uploads for the desk go to a folder of the person's Drive, named in their language", async () => {
  const { call, folders } = fixture();
  assert.deepEqual(await call("prepare"), { folder: "folder" });
  await call("prepare", {}, { ...ada, localization: { ...productLocalization, uiLocale: "zh-CN" } });
  assert.deepEqual(folders, [
    { user: "ada", app: "workbench", place: "backgrounds", appName: "Workbench", placeName: "Backgrounds" },
    { user: "ada", app: "workbench", place: "backgrounds", appName: "工作台", placeName: "背景" },
  ]);
});
