# Open Workspace

Run a self-hosted workspace with file storage, Office editors, an HTTP API and a web interface. This package also includes the `ows` command for connecting to a workspace.

## Start a local workspace

Use Node.js 24.7.0 or later and npm. During the beta, the `latest` tag follows the current beta release.

```sh
npm install -g openworkspace.io
ows start
```

Open the local address shown in the terminal (by default `http://localhost:3010`). On a new installation, follow the setup link printed in the terminal to create the first administrator. Keep that link private.

To run without a global installation, use `npx openworkspace.io start`.

## Keep your data

The default data directory is `~/.open-workspace`. To use another directory or port, pass the same options each time you start the server.

```sh
ows start --data ./workspace-data --port 3010
```

Run `ows start --help` for startup options. See the [installation guide](https://github.com/dream-num/openworkspace/blob/main/docs/guides/installation.md) for network access, databases and optional services.

## Upgrade

For a global npm installation, stop the server and run `npm install -g openworkspace.io@latest`. Restart with the same data directory and options.

For a Linux or macOS service installed with `ows service install`, run `sudo ows upgrade`. The service uses the same npm package it was installed from and keeps its data directory. If the new version fails its readiness check, the service switches back to the previous release.

## Connect from another computer

Use [@openworkspace.io/cli](https://www.npmjs.com/package/@openworkspace.io/cli) on computers that only need terminal access. Both packages provide `ows`, so install just one globally per environment.

[Website](https://openworkspace.io) · [Source](https://github.com/dream-num/openworkspace) · [Issues](https://github.com/dream-num/openworkspace/issues)

Open Workspace is licensed under Apache-2.0. See the included `LICENSE` and `NOTICE` files for terms and third-party notices.
