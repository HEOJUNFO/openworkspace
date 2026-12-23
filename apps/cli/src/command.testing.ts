import { spawn } from "node:child_process";
import { createServer } from "node:http";
import type { AddressInfo } from "node:net";
import { main as here, type Terminal } from "./cli.ts";

/*
 * The command line has two programs: this package, and the desktop client's in Rust (apps/desktop/command). One set of
 * tests holds both together. With OWS_COMMAND naming a debug build of the other, the tests run that: its requests, its
 * waiting and its clock come here and are answered by what the test handed to the terminal.
 */
const program = process.env.OWS_COMMAND;

/** What the program says is parted by this, since one thing said can be many lines. */
const parted = "\u001e\n";

export const main: typeof here = (argv, terminal, env) => program ? there(program, argv, terminal, env ?? {}) : here(argv, terminal, env);

async function there(program: string, argv: string[], terminal: Terminal, env: Record<string, string | undefined>) {
  let broken: unknown;
  const server = createServer(async (request, response) => {
    try {
      const sleep = request.headers["x-testing-sleep"];
      if (sleep !== undefined) {
        if (sleep !== "0") await terminal.sleep(Number(sleep));
        return response.end(String(terminal.now()));
      }
      const chunks: Buffer[] = [];
      for await (const chunk of request) chunks.push(chunk as Buffer);
      const bytes = Buffer.concat(chunks);
      const { "x-testing-url": url, host: _host, connection: _connection, ...sent } = request.headers;
      const text = /json|urlencoded/.test(sent["content-type"] ?? "");
      const answer = await terminal.fetch(String(url), {
        method: request.method, headers: sent as Record<string, string>,
        ...(bytes.length || request.method === "PUT" ? { body: text ? bytes.toString("utf8") : new Uint8Array(bytes) } : {}),
      });
      response.writeHead(answer.status, { ...Object.fromEntries(answer.headers), "set-cookie": answer.headers.getSetCookie() });
      response.end(Buffer.from(await answer.arrayBuffer()));
    } catch (error) {
      broken ??= error;
      request.socket.destroy();
    }
  });
  await new Promise<void>((resolve) => server.listen(0, "127.0.0.1", resolve));
  const child = spawn(program, argv, {
    cwd: terminal.cwd,
    env: {
      PATH: process.env.PATH, SystemRoot: process.env.SystemRoot, ...env, XDG_CONFIG_HOME: terminal.configDirectory,
      OWS_TESTING: `http://127.0.0.1:${(server.address() as AddressInfo).port}/`, ...(terminal.interactive ? { OWS_TESTING_INTERACTIVE: "1" } : {}),
    },
  });
  let out = "", err = "";
  child.stdout.setEncoding("utf8").on("data", (text: string) => { out += text; });
  child.stderr.setEncoding("utf8").on("data", (text: string) => { err += text; });
  const ended = new Promise<number | null>((resolve) => child.on("close", resolve));
  // A command that reads nothing may be done before its input is written, which closes the pipe.
  child.stdin.on("error", () => undefined);
  child.stdin.end(await terminal.stdin?.() ?? "");
  const code = await ended;
  server.closeAllConnections();
  await new Promise((resolve) => server.close(resolve));
  for (const said of out.split(parted).slice(0, -1)) terminal.out(said);
  for (const said of err.split(parted).slice(0, -1)) terminal.err(said);
  // A program that ended by itself has its own words for it. One that did not was stopped by the test.
  if (code === null || code === 101) throw broken ?? new Error(err);
  return code;
}
