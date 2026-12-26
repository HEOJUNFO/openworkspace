import assert from "node:assert/strict";
import { test } from "node:test";
import type { Desk } from "@open-workspace/core/desk";
import { accountsServerOn, type Headers } from "./testing.ts";

/*
 * The Workbench desk through the server's two ways in (HP4): what a person arranges
 * on the page, a program they gave access to reads and arranges with the same capabilities, and the other way round.
 */
for (const engine of ["sqlite", "postgres"] as const) {
  test(`${engine}: a template, a background and its glass are chosen over HTTP and MCP on one desk`, async context => {
    const { call, capability, mcp, person } = await accountsServerOn(context, engine);
    const ada = await person("ada", "member"), bob = await person("bob", "member");
    const http = async <T,>(id: string, input: object, who: Headers) => {
      const answer = await capability(id, input, who);
      assert.equal(answer.status, 200, `${id}: ${JSON.stringify(answer.body)}`);
      return answer.body as T;
    };
    const tool = async (id: string, input: object, who: Headers) => {
      const { result } = (await mcp("tools/call", { name: id.replaceAll(".", "_"), arguments: input }, who)).body as { result: { isError?: boolean; content: { text: string }[] } };
      return { refused: Boolean(result.isError), text: result.content[0].text };
    };
    const told = async <T,>(id: string, input: object, who: Headers) => {
      const { refused, text } = await tool(id, input, who);
      assert.equal(refused, false, text);
      return JSON.parse(text) as T;
    };

    const first = await http<Desk>("workbench.desk.get", {}, ada);
    assert.deepEqual([first.isDefault, first.backdrop, first.glass], [true, "calm", true]);
    const lead = first.templates.find(({ id }) => id === "lead")!;

    // A program sets the desk up; the page shows it.
    const set = await told<Desk>("workbench.desk.update", { widgets: lead.widgets, backdrop: "dusk", glass: false, expectedVersion: first.version }, ada);
    const seen = await http<Desk>("workbench.desk.get", {}, ada);
    assert.deepEqual([seen.widgets, seen.backdrop, seen.glass, seen.isDefault, seen.version], [set.widgets, "dusk", false, false, set.version]);

    // Moving widgets on the page leaves the background alone, and an older desk is refused on both ways in.
    const moved = await http<Desk>("workbench.desk.update", { widgets: [...seen.widgets].reverse(), expectedVersion: seen.version }, ada);
    assert.deepEqual([moved.backdrop, moved.glass], ["dusk", false]);
    assert.equal((await tool("workbench.desk.update", { widgets: lead.widgets, expectedVersion: seen.version }, ada)).refused, true);
    assert.equal((await capability("workbench.desk.update", { widgets: lead.widgets, expectedVersion: seen.version }, ada)).status, 409);
    assert.equal((await tool("workbench.desk.update", { widgets: lead.widgets, backdrop: "https://example.com/a.webp", expectedVersion: moved.version }, ada)).refused, true);

    // Back to the desk everyone has, background included.
    const back = await told<Desk>("workbench.desk.restore", { version: 0, expectedVersion: moved.version }, ada);
    assert.deepEqual([back.isDefault, back.backdrop, back.glass, back.widgets], [true, "calm", true, first.widgets]);
    assert.equal((await http<Desk>("workbench.desk.get", {}, bob)).isDefault, true);

    // A picture of Ada's own goes to her Drive, into the folder the Workbench asks for, and a program puts it under her desk.
    const { folder } = await told<{ folder: string }>("workbench.upload.prepare", {}, ada);
    assert.deepEqual(await http("workbench.upload.prepare", {}, ada), { folder });
    const upload = async (name: string, mediaType: string, who: Headers, parentId: string | null = null) => {
      const made = await call("POST", "/workspace-api/files", { kind: "upload", name, parentId, mediaType, size: 4 }, who);
      assert.equal(made.status, 201, JSON.stringify(made.body));
      const sent = await call("PUT", `/workspace-api/files/${made.body.id}/bytes`, Buffer.from([1, 2, 3, 4]), { ...who, "content-type": "application/octet-stream" });
      assert.equal(sent.status, 200, JSON.stringify(sent.body));
      return made.body.id as string;
    };
    const picture = await upload("hill.jpg", "image/jpeg", ada, folder);
    const own = await told<Desk>("workbench.desk.update", { widgets: lead.widgets, picture, expectedVersion: back.version }, ada);
    assert.deepEqual([own.backdrop, own.picture, own.glass, typeof own.pictureVersion], ["own", picture, true, "number"]);
    assert.deepEqual(await http<Desk>("workbench.desk.get", {}, ada), own);
    // Someone else's file, and one that is no picture, are refused on both ways in.
    const notes = await upload("notes.txt", "text/plain", ada), foreign = await upload("sea.png", "image/png", bob);
    for (const id of [notes, foreign]) {
      const input = { widgets: lead.widgets, picture: id, expectedVersion: own.version };
      assert.equal((await tool("workbench.desk.update", input, ada)).refused, true);
      assert.ok([400, 404].includes((await capability("workbench.desk.update", input, ada)).status));
    }
    // In Trash, it is still named and has no version to show; taken out again, it is back.
    await http("drive.file.trash", { id: picture }, ada);
    const without = await http<Desk>("workbench.desk.get", {}, ada);
    assert.deepEqual([without.backdrop, without.picture, "pictureVersion" in without], ["own", picture, false]);
    await http("drive.file.restore", { id: picture }, ada);
    assert.equal((await http<Desk>("workbench.desk.get", {}, ada)).pictureVersion, own.pictureVersion);
  });
}
