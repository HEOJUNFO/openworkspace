# 0140 Web views in the desktop client

Date: 2026-12-24. Status: accepted.

## Context

[Decision 0138](0138-native-desktop-client.md), item 7, draws the client natively and leaves a web view for what is made of web content: the Univer editors, Sites, Forms, and mail whose layout ordinary text cannot carry. Such a view is locked to the workspace's address and has no access to the client.

A web view is a window of the system inside ours. Whatever the client draws over it, a menu, a dialog or the search, has to stay visible, and what a person typed last has to be saved before the view goes away.

Three ways were tried with a document of a running workspace:

| Way | For | Against |
| --- | --- | --- |
| `gpui-webview` 1.1.0, on `wry` 0.57 | One interface for the three systems | On macOS it lies over what GPUI draws, passes no key equivalents, does not tell a frame's navigation from the page's or a click from a script, reports no failure to load, and allows the camera by default. Its scripts run in the page's own world |
| WebKit's own view in GPUI's `NativeView` | Lies beneath what GPUI draws, so that menus and dialogs show over the live page. Every question WebKit asks is answered by us | macOS only |
| A browser engine of our own in the package | The same page everywhere | More than 100 MB, and a second browser to keep safe |

## Decision

The crate `ows-web` holds every web view of the client. On macOS it is `WKWebView` in a `NativeView`, through `objc2-web-kit`. On Windows and Linux it is WebView2 and WebKitGTK through `gpui-webview` and `wry`. No other crate knows which one it is.

- **The session** goes into the view's own cookie store, in memory, and is taken out when the person leaves the workspace. A script of the page cannot read it.
- **The way out is closed.** The view goes nowhere but to the workspace's address and the address its Sites are served from. Everything else opens in the browser. Camera and microphone are refused. A message from the page is taken only by its type and its origin.
- **Leaving waits.** Closing a tab or the window, quitting, taking an update and signing out ask the pages first, wait until they have saved, and ask the person after 8 seconds.
- **Given text** with a layout of its own, such as a complex mail, runs no script and fetches no picture until the person allows it.

## Consequences

- The package holds no browser. On Windows the client needs the WebView2 runtime, a part of Windows 11 that Microsoft also gives to Windows 10 through its updates. Where it is missing the client says that the page cannot be shown and offers the browser. On Linux it needs WebKitGTK 4.1, which the Debian package names among what it depends on.
- On Windows and Linux the view covers what GPUI draws. It is hidden while something of the client lies over it.
- On Linux the view needs X11 or XWayland. Under Wayland alone the client says so and offers the browser.
- Each page is a process of the system and takes 300 to 470 MB with a document open. A file that is not looked at is saved and put to sleep.
- The page is the one of the workspace, so an editor in the client is as new as the server.
- WebKit, WebView2 and Chrome differ. `apps/desktop/web/tests/pages.rs` and the tests of the apps that show pages drive real windows.
