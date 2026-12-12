import assert from "node:assert/strict";
import { installed } from "../../apps/api/src/modules.ts";
import { compose } from "../../apps/api/src/server.ts";
import { PAGE } from "../../apps/api/src/testing.ts";
import { CHAT_REPOSITORY, type ChatRepository } from "../../modules/chat/server/repository.ts";
import { readConfig } from "../../platform/server-core/src/config.ts";
import { PLATFORM_API, type ServerModule } from "../../platform/server-core/src/module.ts";
import { SEARCH_REPLICAS, type SearchReplicas } from "../../platform/server-core/src/search-replicas.ts";
import { observeApi } from "./metrics.ts";

// Each serving process joins the cluster and opens its own pool. IPC carries timings only
// between cells, keeping the HTTP client and assertions off both API event loops.
let repository!: ChatRepository;
let replicas!: SearchReplicas;
const observer: ServerModule = {
  manifest: { id: "chatbench", version: "1.0.0", platform: PLATFORM_API, requires: [CHAT_REPOSITORY, SEARCH_REPLICAS], testing: true },
  start(_host, services) {
    repository = services.get(CHAT_REPOSITORY);
    replicas = services.get(SEARCH_REPLICAS);
    return {};
  },
};
const config = readConfig({
  ...process.env, WORKSPACE_SEARCH_ENGINE: "replicas", WORKSPACE_TESTING: "1",
  WORKSPACE_AUTH: "oidc", WORKSPACE_URL: PAGE, WORKSPACE_OIDC_ISSUER: "http://127.0.0.1:9", WORKSPACE_OIDC_CLIENT_ID: "workspace",
  WORKSPACE_MODULES: "organization,authorization,admin,files,drive,chat,chatbench",
});
assert.ok(config.node && config.database === "postgres" && process.send);
const server = await compose(config, [...installed, observer]);
const original = repository.searchProviderEvents;
let sql = 0;
repository.searchProviderEvents = (...args) => { sql++; return original.apply(repository, args); };
const metrics = observeApi(repository, server.app.server, replicas);
await server.app.listen({ host: config.host, port: config.port });
process.on("message", command => {
  if (command === "begin") {
    metrics.begin();
    process.send!("started");
  } else {
    assert.equal(command, "finish");
    const result = metrics.finish();
    assert.equal(sql, 0, "no SQL fallback during warmup or measurement");
    assert.equal(replicas.stats().searchFallbacks, 0);
    process.send!(result);
  }
});
process.once("disconnect", () => process.exit(0));
process.send("ready");
