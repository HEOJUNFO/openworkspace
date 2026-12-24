import assert from "node:assert/strict";
import { test } from "node:test";
import { localDemoHost } from "./demo-host.ts";

test("BP70: hide unsolicited sharing on loopback without hiding a reachable deployment", () => {
  for (const hostname of ["localhost", "LOCALHOST.", "dev.localhost", "127.0.0.1", "127.10.20.30", "[::1]", "[::ffff:7f00:1]", "0.0.0.0"]) {
    assert.equal(localDemoHost(hostname), true, hostname);
  }
  for (const hostname of ["ows.example.org", "192.168.1.12", "127.example.org", "localhost.example.org", "[2001:db8::1]"]) {
    assert.equal(localDemoHost(hostname), false, hostname);
  }
});
