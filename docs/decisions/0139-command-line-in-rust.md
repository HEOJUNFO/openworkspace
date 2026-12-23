# 0139 The desktop client's command line in Rust

Date: 2026-12-24. Status: accepted.

## Context

The desktop client brings the `ows` command with it (DT7, DT9, DAT-26), so that whoever has the client has the command line without installing Node.js. [Decision 0138](0138-native-desktop-client.md) writes the client in Rust. The first packages held the command line of `apps/cli` together with a Node.js to run it. Node.js was 122 MB on macOS, more than everything else in the package together.

Three ways were open:

| Way | For | Against |
| --- | --- | --- |
| Bring Node.js | One implementation | Most of the download is a runtime. A second runtime to keep free of vulnerabilities on three systems |
| Use a Node.js the computer has | One implementation, small | Few computers have one. The command would work for some people |
| Write it again in Rust | Small, starts at once, uses the client's HTTPS and trust store | Two implementations that could drift apart |

## Decision

The client's `ows` is a program in Rust, in `apps/desktop/command`. `apps/cli` stays the command line of the npm package, and it alone has the commands that run a server.

- The commands were never written down in the command line: they come from the workspace's catalog. A new capability is a command in both without a change.
- What is text is shared: the help and the media types are written once, in `apps/cli`, and `pnpm check` compares the copy.
- One set of tests holds both. `apps/cli/src/cli.test.ts` and `tests/cli.spec.ts` run either program, chosen by `OWS_COMMAND`, and the workflow of the client runs the first on the three systems.

## Consequences

- The client's package holds no Node.js. Its size is recorded in the [client's design](../../apps/desktop/DESIGN.md#packages-and-updates).
- A change to a command that both have is made twice. A test says when one was forgotten.
- Both read the same file with the sign-in, so a person who has both signs in once.
- `ows version` of the client is the client's version. The npm package's is the platform's.
