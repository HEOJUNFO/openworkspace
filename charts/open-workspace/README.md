# open-workspace

A Helm chart that ports `compose.yaml` (together with `compose.chat.yaml` and `compose.turn.yaml`) from the [open-workspace](https://github.com/dream-num/open-workspace) repository.

Default deployment:

| Component | Description | Default |
| --- | --- | --- |
| workspace | Main service (API + collaboration + page, port 3010, data directory `/data`) | Enabled |
| postgresql | PostgreSQL 17 StatefulSet + PVC | Enabled |
| covers | File cover rendering (headless Chromium, 3020) | Disabled |
| media | Call media service (mediasoup, control port 3030, media port 44000) | Disabled |
| recorder | Call recording, as a sidecar container in the media Pod (3040, RTP over loopback) | Disabled |
| call-voice | Call voice service (captions / proxy hearing, 3070 + RTP 53000-53199), as a sidecar container in the workspace Pod | Disabled |
| chat | Tuwunel Matrix homeserver (6167) | Disabled |
| turn | coturn relay (3478 / TLS / 49152-49161) | Disabled |
| Certificate | cert-manager certificate (`istio-ingress` namespace) | Enabled |
| Gateway / VirtualService / DestinationRule | Istio ingress, HTTPS | Enabled |

## Prerequisites

- The cluster already has an Istio ingress gateway (default selector `istio: ingress`) and the `networking.istio.io/v1beta1` CRDs.
- cert-manager is installed with the default `letsencrypt-prod` ClusterIssuer (change `certificate.issuerRef` to use your own issuer).
- The DNS A record for `open-workspace.example.com` points to the ingress gateway address (default `publicHost`). The certificate is issued through DNS-01, but traffic still needs this record.
- If your images are private, create an image pull Secret in the namespace and reference it in `imagePullSecrets`.

## Installation

```bash
helm upgrade --install open-workspace charts/open-workspace \
  --namespace univer --create-namespace \
  --set image.tag=<immutable-tag> \
  --set workspace.auth=accounts
```

The command above uses the default images in **Images** below. Build and push the Open Workspace images yourself, for example with the `Build and push images` workflow, and override the component image fields when your registry differs from the defaults.

The default configuration renders `https://open-workspace.example.com`: port 80 on the Gateway redirects with a 301 to 443, and 443 uses `open-workspace-host-credential`. When deploying, override the defaults with your own domain, images, storage, secrets and so on, usually through `-f values.yaml`.

After the first install:

```bash
kubectl -n istio-ingress get certificate,certificaterequest
kubectl -n univer rollout status deploy/open-workspace
kubectl -n univer port-forward svc/open-workspace 3010:3010 &
curl -f http://127.0.0.1:3010/workspace-api/health/ready
```

With `accounts` or `oidc`, the first administrator is designated through the set-up link in the logs:

```bash
kubectl -n univer logs deploy/open-workspace | grep -i "Set up the workspace"
```

## Images

> **Build and push the Open Workspace images yourself before deploying.** The defaults point to `ghcr.io/dream-num/*`, which the `Build and push images` workflow in `.github/workflows/acr-images.yml` produces when you choose the GitHub target. If those packages are not available to your cluster, push copies to a registry it can pull from and point the component image settings at them:
>
> `image` (workspace), `covers.image`, `media.image`, `recorder.image` and `callVoice.image`.

| Component | Default image |
| --- | --- |
| workspace | `ghcr.io/dream-num/open-workspace:latest` |
| covers | `ghcr.io/dream-num/open-workspace-covers:latest` |
| media | `ghcr.io/dream-num/open-workspace-media:latest` |
| recorder | `ghcr.io/dream-num/open-workspace-recorder:latest` |
| call-voice | `ghcr.io/dream-num/open-workspace-call-voice:latest` |
| postgresql | `docker.io/library/postgres:17` |
| chat | `ghcr.io/matrix-construct/tuwunel:v2.0.0` |
| turn | `docker.io/coturn/coturn:4.6.3` |

`image.tag` defaults to `latest`; in production, set an explicit immutable tag. The PostgreSQL, Tuwunel and coturn images are not published by this repository. If the cluster cannot reach Docker Hub or GHCR, change `registry` and `repository` to an internal mirror.

## Database

Built-in PostgreSQL (default):

```yaml
postgresql:
  enabled: true
  auth:
    username: workspace
    database: workspace
    password: ""   # When empty, a password is generated and stored in a Secret
```

To use an external PostgreSQL, disable the built-in one and fill in the connection details:

```yaml
postgresql:
  enabled: false
database:
  external:
    host: pg.example.com
    port: 5432
    name: workspace
    username: workspace
    password: "<password>"
    sslmode: require
```

You can also supply a full connection string, or reference an existing Secret:

```yaml
database:
  external:
    url: postgres://workspace:...@pg.example.com:5432/workspace?sslmode=require
```

```yaml
database:
  external:
    existingSecret: open-workspace-db
    urlKey: WORKSPACE_DATABASE_URL
```

PostgreSQL startup options can also be appended to the URL. Note that the workspace uses node-postgres, which does not accept unknown query parameters such as `TimeZone`; write the session time zone as `options`:

```yaml
database:
  external:
    host: postgresql.database
    port: 5432
    name: univer
    username: postgres
    password: "<password>"
    sslmode: disable
    options: "-c timezone=Asia/Shanghai"
```

The generated `WORKSPACE_DATABASE_URL` looks like
`postgres://postgres:<password>@postgresql.database:5432/univer?sslmode=disable&options=-c%20timezone%3DAsia%2FShanghai` and is stored in the Secret created by the chart.

An external database needs PostgreSQL 15+, and the connecting role must own the database (the SDK creates the `collaboration` schema itself).

## Secrets

The chart creates `<fullname>-secrets`, containing:

- `WORKSPACE_SECRET_KEY` (`openssl rand -base64 32`; keep it once generated)
- `WORKSPACE_DATABASE_URL`, `POSTGRES_PASSWORD`
- The shared secrets for each optional component (`WORKSPACE_RTC_*`, `WORKSPACE_RECORDING_SECRET`, `WORKSPACE_CHAT_MATRIX_JWT_KEY`)
- Configured `UNIVER_LICENSE` / `UNIVER_LICENSE_KEY`, `WORKSPACE_OIDC_CLIENT_SECRET`

Generated values are read back from the existing Secret in the cluster through `lookup`, so upgrades do not change them. **Do not delete this Secret**: once `WORKSPACE_SECRET_KEY` changes, the keys wrapped in the database can no longer be decrypted.

You can also point `secrets.existingSecret` at your own Secret; in that case the chart does not create a Secret, and the key names must match the table above.

## Optional components

### covers

```yaml
covers:
  enabled: true
```

The workspace automatically receives `WORKSPACE_COVERS_URL=http://<fullname>-covers:3020`. The rendering page in the image works according to the license at build time; `license.browserLicense` is passed to the container as `VITE_UNIVER_LICENSE`.

`covers.networkPolicy.enabled` is enabled by default. It uses a NetworkPolicy to deny all outbound traffic from the renderer, matching the internal `render` network in compose. If the cluster CNI does not enforce NetworkPolicy, this restriction has no effect.

`covers.pictures` corresponds to the per-image limits added upstream (`WORKSPACE_PICTURES_*`): `maxSide`, `maxMegapixels`, `maxMegabytes`, `timeoutSeconds`, `maxMemoryMegabytes` and `concurrency` use the service defaults when left empty; `heicDecoder` is the program path for a HEIC reader installed in a self-built image (the upstream image does not include one).

### media (calls)

```yaml
media:
  enabled: true
  rtc:
    announcedAddress: 47.100.x.x   # Required: the address participants can actually reach
  rtcService:
    type: LoadBalancer            # Or NodePort / ClusterIP + your own ingress
    annotations: {}               # On ACK, you can specify the SLB instance and bandwidth
  ports:
    - { name: rtc-udp, port: 44000, protocol: UDP }
    - { name: rtc-tcp, port: 44000, protocol: TCP }
```

The address of the `<fullname>-media-rtc` Service must equal `announcedAddress`. If `rtc.ports` is changed to a port range (such as `44000-44003`), the `ports` list must also be filled in one entry at a time.

`rtc.sharedUdpReceiveBytes` sets `WORKSPACE_RTC_SHARED_UDP_RECEIVE_BYTES` (leave it empty or 0 to use the system value). Fill it in only when you need to increase the UDP receive queue of the shared worker port, and also check the node kernel socket limit.

`rtcService.type` defaults to `ClusterIP`. In that case, you need your own load balancer to forward `media.ports` (default `44000/UDP`, `44000/TCP`) to the `<fullname>-media-rtc` Service, and set `announcedAddress` to the address participants actually reach (usually the load balancer's public IP). To have ACK create an SLB directly, set `rtcService.type` to `LoadBalancer`; for NodePort plus manual listening, add `nodePort` to each `media.ports` entry and change the type to `NodePort`.

### call-voice (call voice)

```yaml
callVoice:
  enabled: true    # Requires media.enabled
media:
  enabled: true
  rtc:
    exitAddresses: "127.0.0.1,::1,10.0.0.0/8"   # Must include the workspace Pod network
```

The call-voice control endpoint speaks HTTP only, while the workspace accepts only HTTPS or loopback HTTP addresses. It therefore runs as the second container in the workspace Pod: the workspace reaches it at `http://127.0.0.1:3070`, with no extra TLS or domain. The media service needs to send each microphone stream to the workspace Pod IP, so:

- The workspace automatically receives `WORKSPACE_RTC_CALL_VOICE_URL=http://127.0.0.1:3070`, `WORKSPACE_RTC_CALL_VOICE_SECRET` and `WORKSPACE_RTC_CALL_VOICE_ADDRESSES=$(POD_IP)` (the Pod IP is injected through the downward API).
- The media service's `WORKSPACE_RTC_EXIT_ADDRESSES` must allow the workspace Pod network (usually the cluster Pod CIDR; keep `127.0.0.1,::1` when the recorder is also enabled). The chart fails if `media.rtc.exitAddresses` is empty.
- Inside the workspace Pod, call-voice listens on `WORKSPACE_CALL_VOICE_LISTEN_IP=0.0.0.0` and `WORKSPACE_CALL_VOICE_RECEIVE_IP=$(POD_IP)`. UDP `callVoice.ports` (default `53000-53199`) must be reachable from the media Pod; across Pods, media uses SRTP.
- `callVoice.sessions`, `tracks`, `level`, `hangoverMs`, `sessionIdleSeconds`, `codec` and `node` map to the server-side `WORKSPACE_CALL_VOICE_*` variables; leave them empty to use the image defaults.
- With the current single-replica default configuration, no extra Service is needed. With multiple replicas, each workspace Pod runs its own call-voice, and the workspace still uses its own loopback.

### recorder (recording)

```yaml
recorder:
  enabled: true   # Requires media.enabled=true
  persistence:
    size: 20Gi
```

Consistent with compose's `network_mode: service:media`, the recorder runs as the second container in the media Pod. Recording RTP uses loopback inside the Pod, so no extra Service or address allowance is needed. When enabled, the workspace automatically receives:

- `WORKSPACE_RECORDING_URL=http://<fullname>-media:3040`
- `WORKSPACE_RECORDING_SECRET`

Recording permission and format are now managed by Admin by default (**Admin › Apps › Recording**); the chart no longer hardcodes `WORKSPACE_RECORDING_ALLOWED=true`. To pin them from the deployment environment, use:

```yaml
workspace:
  recording:
    allowed: "true"      # Empty lets Admin manage it (initially off); "false" disables it entirely
    outputFormat: webm   # mp4 (default) or webm; empty follows Admin
```

`allowed: "false"` overrides the Admin setting. To restore it, change it back or leave it empty in the chart and restart.

### chat (Tuwunel)

```yaml
chat:
  enabled: true
  serverName: chat.internal
```

The workspace automatically receives `WORKSPACE_CHAT_MATRIX_URL` and `WORKSPACE_CHAT_MATRIX_JWT_KEY`. The built-in SQLite/PostgreSQL Chat remains the default implementation; enable this component only when you need a Matrix homeserver.

### turn (coturn)

```yaml
turn:
  enabled: true
  host: turn.open-workspace.example.com
  externalIP: 203.0.113.10
  realm: turn.open-workspace.example.com
  allowedPeerIP: 203.0.113.10       # The media service's public address
  publicTLSPort: 5349               # Port 443 on the entry LB belongs to Istio; TURN TLS uses 5349
  service:
    enabled: true
    type: ClusterIP
  tls:
    secretName: open-workspace-turn-tls
    certManager:
      enabled: true                 # Issues a certificate for turn.host in the release namespace
      issuerRef:
        name: letsencrypt-prod
        kind: ClusterIssuer
```

`hostNetwork` defaults to `false`: the chart creates a `<fullname>-turn` ClusterIP Service that exposes `3478/UDP`, `3478/TCP`, `5349/TCP` (TLS) and `49152-49161/UDP`, 10 relay ports in total (`service.relayPorts: true`; Kubernetes Services do not support port ranges, so the chart expands them one by one). Each relay port needs a listener on the LB/Envoy; 10 ports support roughly 10 concurrent TURN allocations. With more users, increase `ports.relayMin`/`ports.relayMax` and add the corresponding listeners. Each client in a call that uses TURN takes about one relay port.

When `turn.tls.certManager` is enabled, the chart creates a `Certificate` in the release namespace (`dnsNames` is `turn.host`), and the issued Secret is mounted directly into the TURN Pod. You still need a DNS record for `turn.host` pointing to the LB.

When `turn.urls` is empty, the chart generates it from `host`:

```text
stun:<host>:3478,turn:<host>:3478?transport=udp,turn:<host>:3478?transport=tcp,turns:<host>:5349?transport=tcp
```

Because TCP 443 on the entry LB is already used by Istio, the default TURN TLS port is 5349 and cannot cover corporate networks that allow only 443. If you need 443 or an independent public IP, set `hostNetwork` to `true` and bind an EIP to the node, and remove `service` or adjust the LB.

## Certificates and ingress

```yaml
publicHost: open-workspace.example.com
certificate:
  enabled: true
  namespace: istio-ingress
  secretName: open-workspace-host-credential
  issuerRef:
    name: letsencrypt-prod
    kind: ClusterIssuer
istio:
  enabled: true
  gateway:
    name: open-workspace-gateway
    namespace: ""            # Defaults to the release namespace
    ingressSelector:
      istio: ingress
```

If the certificate is managed elsewhere, set `certificate.enabled` to `false` and point `certificate.secretName` at an existing TLS Secret in `istio-ingress`.

`istio.virtualService.timeout` defaults to `24h` (some Istio validation does not accept `0s`); large file uploads and long-lived collaboration connections need it.

## Validation

```bash
helm lint charts/open-workspace

helm template open-workspace charts/open-workspace --namespace univer > /tmp/open-workspace.yaml
kubectl apply --dry-run=client --validate=false -f /tmp/open-workspace.yaml

# Enable all optional components
helm template open-workspace charts/open-workspace --namespace univer \
  --set covers.enabled=true \
  --set media.enabled=true --set media.rtc.announcedAddress=1.2.3.4 \
  --set recorder.enabled=true \
  --set chat.enabled=true \
  --set turn.enabled=true --set turn.host=turn.open-workspace.example.com \
  --set turn.externalIP=1.2.3.4 >/dev/null
```

## Upgrades and data

```bash
helm upgrade open-workspace charts/open-workspace --namespace univer --reuse-values
```

- The workspace uses the `Recreate` strategy with an RWO PVC; `terminationGracePeriodSeconds: 60` leaves room for the default 30-second graceful shutdown of `WORKSPACE_DRAIN_SECONDS`.
- Data volumes survive `helm uninstall`: the workspace's `<fullname>-data` and the recorder's `<fullname>-media-recorder` carry `helm.sh/resource-policy: keep`; PostgreSQL's `data-<fullname>-postgresql-0` and chat's `data-<fullname>-chat-0` are created by StatefulSets and are not managed by Helm. Delete them manually only after confirming they are no longer needed.
- When reinstalling after an uninstall, PVCs with the keep policy still exist. Point `persistence.existingClaim` / `recorder.persistence.existingClaim` at them, or delete the old PVCs first.

## Synchronization with upstream

The chart is aligned with the open-workspace deployment surface changes of 2026-12-21:

- covers added per-image limits and HEIC reader configuration (`covers.pictures` → `WORKSPACE_PICTURES_*`); the compose covers profile added these variables at the same time.
- Recording permission no longer defaults to `WORKSPACE_RECORDING_ALLOWED=false`; it is left to Admin. The recording format (mp4/webm) is also chosen by Admin, and the chart provides `workspace.recording.*` as fixed values.
- media added `WORKSPACE_RTC_SHARED_UDP_RECEIVE_BYTES` (`media.rtc.sharedUdpReceiveBytes`).
- The main image's Dockerfile now builds the Rust engines' napi bindings and sets `WORKSPACE_LOCAL_RECORDER=off`; the image is still a single process, port 3010, data directory `/data`, and the chart needs no new workload.
- The upstream `.github/workflows/acr-images.yml` now builds `open-workspace-call-voice` and `open-workspace-llm`. The chart adds call-voice as an optional sidecar (see above); `open-workspace-llm` still requires mounting the model directory manually and is not yet part of the chart.
- Local recording tools, OCR, speech, local LLM, native Mail and similar capabilities are not orchestration objects in compose: the first ones come from a host installation or a separate service, and the chart adds no new workloads for them. Add them as needed following the existing optional components.

## Known boundaries

- `workspace.auth` defaults to `accounts` (matching the upstream `pnpm start` default): on first start, designate the first administrator from the set-up link in the logs. `local` is compose's single-user default, where anyone who can reach the domain is the owner; `oidc` connects to a company identity provider.
- Only Istio ingress is supported (there is no Ingress version).
- `media.announcedAddress` and TURN's `externalIP` depend on the cluster's load balancing / node network; the chart does not determine these addresses for operations.
- recorder and media share a Pod, so they are released and restarted together; this preserves compose's loopback RTP semantics.
- media's `announcedAddress` is also used as the target address for media entry (call-voice proxy speaking), and entry uses random UDP ports. If media is exposed through an LB that forwards only 44000, captions/hearing (MA2) works, but proxy speaking (MA3) may not; media's UDP port range must be reachable (hostNetwork + public IP, or a dedicated LB/IP).
- When TURN and media are behind the same LB/Envoy, media's outbound source address may not match its `announcedAddress` and TURN's peer permission may reject the relay; run a real TURN test with Meet before going live. If it fails, switch media and TURN to `hostNetwork` and bind public IPs/EIPs, or use a setup that guarantees the source address matches.
- compose's `init: true` has no Kubernetes equivalent. If a layer above relies on it to reap orphan processes created inside the container, add an init process to the image.
- The Gateway name is fixed to `open-workspace-gateway`, so only one such release fits in a namespace. For multiple environments, use separate namespaces or override `istio.gateway.name`.
