# Desktop client

The desktop client is the workspace as an app of its own on macOS, Windows and Linux. A person who uses it is signed in as themselves: every permission, notification and sign-in rule that holds for them in the browser holds there.

## Getting it

Open the account menu in the workspace and choose "Get the desktop app", or go to `#/desktop`. The page offers the package for the computer you are at and lists the others.

| System | Needs | Package |
| --- | --- | --- |
| macOS | 13 Ventura or later, Apple silicon or Intel | `.dmg` |
| Windows | Windows 10 version 1903 or later | `.exe`, for the signed-in user, without administrator rights |
| Linux | glibc 2.35 or later (Ubuntu 22.04, Debian 12, Fedora 36), a desktop with Wayland or X11, and Vulkan | `.deb`, or `.tar.gz` for other distributions |

At its first start the client asks for the workspace's address: a domain or an IP address, with or without a port. It opens the browser, where one click connects it. "Open in the desktop app" in the account menu goes the other way and opens the place on the screen.

## The command line

The client brings the `ows` command with it. In the client, Settings › This computer puts it where the terminal finds it. Sign it in with `ows login`: a program keeps a sign-in of its own, with the access you choose for it ([MCP and programs](mcp.md)).

## Updates

The client asks the workspace it is connected to which version belongs to it, downloads that version and offers to restart. It takes an update only when it carries the signature of whoever built the client. A workspace can therefore offer an update and cannot make one.

## When the client ends unexpectedly

It writes a report on the computer and shows it at the next start. Nothing is sent before the person has seen it and chosen to. A report that is sent goes to the workspace's own server log and to the event `identity.desktop.ended`, which a flow or a subscribed address can take further.

## A workspace without the internet

A server release describes the client that belongs to it, and people download the packages where the project publishes them. To give them out from the workspace instead:

1. On a computer with the internet, download from the project's release `desktop.json`, `desktop.json.sig` and the packages your people need.
2. Put them in one folder on the server, with their names unchanged.
3. Set `WORKSPACE_DESKTOP_PACKAGES` to that folder. The server takes new files up within a minute.

A package that is not in the folder still leads to the project's address, which a network without the internet does not reach.

## Turning it off

`identity.desktopAccess` in Admin decides whether an organization's people may use the client. Turned off, no computer can be connected, and connected ones stop at their next call. Admin › Security › Session control lists the computers of a member and ends their sessions.

## Building your own

`pnpm desktop:package` builds the package for the system it runs on. A build of your own needs a key of your own for its updates: [apps/desktop](../../apps/desktop/README.md) says how.
