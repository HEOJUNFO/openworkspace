# Workbench acceptance

| Scenario | Evidence |
| --- | --- |
| An administrator chooses the organization start page. Deep links, group settings and personal preferences continue to apply. | [Start page](../../tests/start-page.spec.ts) |
| Without workspace search, find tasks, projects and files by name, in one order, while Calendar fails. | [Workbench](../../tests/workbench.spec.ts) |
| Search by file name and document body, exclude trashed folders and their contents, find an event years ahead, filter by app and return to the desk by clearing the field. | [Workbench](../../tests/workbench.spec.ts) |
| Browse by file type without a keyword, refine workspace results and reach matches by keyboard from Workbench or Agent. | [Workspace search](../../tests/workspace-search.spec.ts) |
| Two members land on their own desks. | [Start page](../../tests/start-page.spec.ts) |
| Retain a reopened completion, exclude delegated and inaccessible records and verify HTTP and MCP agree. | [History](server/history.test.ts) and [Workbench](../../tests/workbench.spec.ts) |
| Summarize a period by the dates of the caller's time zone, leave out what is open again, name results first, and agree over HTTP and MCP. | [History](server/history.test.ts) and [Workbench](../../tests/workbench.spec.ts) |
| Change retention in Admin, reject invalid choices, and mark an older period incomplete. Preserve the subscription replay period. | [Workbench](../../tests/workbench.spec.ts) and [event storage](../../platform/server-core/src/events/testing.ts) |
| With a secretary, this week's numbers on the desk put the question in its composer and nothing is sent. | [Secretary handoff](../../tests/agent.spec.ts) |
| Workbench leads the Slack rail when installed and is omitted from More. | [Rail tests](../../interfaces/slack/arrange/navigation.test.ts) |
| The Google launcher starts with Workbench beside Admin or a full-width Workbench link for members without Admin. | [Launcher](../../tests/home.spec.ts) and [member access](../../tests/start-page.spec.ts) |
| Keep both language catalogs in sync. | [Messages](client/messages.test.ts) |
| Open management destinations in both packs, handle an empty list, and remove duties when a grant is revoked. | [Responsibilities](../../tests/management.spec.ts) |

## Widget desk

Steps for [decision 0141](../../docs/decisions/0141-workbench-desk.md) and the [design](DESIGN.md#widget-desk). The desk became the first view on 2026-12-25, and the page of statistics is gone.

- [x] **HP2 Contracts and grid.** `ModuleManifest.widgets` with the declaration, `AppManifest.widgets` with the drawing, the arrangement's schema in core, `workbench.desk.{get,update,restore}` with their event, and the grid with the quiet background and Workbench's own widget, work rhythm. Calendar's widget in its first three sizes proves the contract across modules.
- [x] **HP3 Arranging.** Drag, resize, the menu, the dialog for adding, undo, and the phone layout.
- [ ] **HP4 App widgets.** Decisions, Calendar's month and week, Chat, Tasks, Mail, secretary, Drive, Projects, Meet and Flows, each in its own module. Done: all but Meet and Flows.
- [ ] **HP5 General widgets.** Notification statistics with `notifications.attention.summary`, focus time and colleagues' time. The desk becomes the first view. Done: all but colleagues' time.
- [ ] **HP6 Background and color.** Own picture, color modes, and the secretary's use of the desk. Done: seven built-in backgrounds, a picture of one's own from Drive, frosted glass and seven templates, chosen on a preview of the whole desk.
- [ ] **HP7 Parts and watches.** The part contract in core and its renderer in client-core, taken over by Copilot's answers. `workbench.watch.*`, the recipes for a project, a file and a person, and the condition that ends a watch. Works without a model.
- [ ] **HP8 The secretary's share.** A watch from a sentence, the written conclusion with its sources, and the first tile that follows the day.

HP2 and HP3 run in [workbench-desk.spec.ts](../../tests/workbench-desk.spec.ts) (mouse, keyboard, touch, HTTP and MCP, both packs, themes and languages) and [desk.test.ts](server/desk.test.ts) (versions, another person's desk, an app turned off). The desk is a setting, and the contract tests of the settings store hold it together on both databases.

| Step | Scenario |
| --- | --- |
| HP2 | A person changes the desk over HTTP, MCP and the command line, and the open page follows. A second window with an old version is refused and shows the current desk. Another person's desk is never returned. |
| HP3 | Move, resize and remove with the keyboard alone, undo, then move with touch at 390 px. The order survives a reload and a change from six to four columns. |
| HP4 | For every widget and size, in English and Simplified Chinese, light and dark, Google and Slack, at 1280, 720 and 390 px: no label or action is cut off and contrast is at least 4.5:1. |
| HP4 | Decide the last pending item from its tile: the tile leaves, the next widget moves up, and the decision appears in the source app. An item that requires detail opens the Detail Panel. |
| HP4 | Stop Calendar: its widget offers a retry and the others work. |
| HP4 | Disable an app whose widget is on the desk, open the page, enable it again: the widget returns to its place and size. |
| HP4 | A new member, a day without meetings, an unconnected mailbox and a mailbox that stopped answering each show their own state. No widget shows a chart of zeros. The old mail stays with its time, and a retry brings the new one. |
| HP4 | Without a model there is no secretary widget, drafted reply or notice, and the other widgets move up. With a model they return in their places. |
| HP5 | Two people receive different notifications. Each sees only their own counts, by their own time zone, and the counts match the list. An administrator gets no figures about one person. |
| HP5 | Accept the suggestion for a kind of notification: the next one goes to the list without interrupting. Undo it in the preferences. |
| HP6 | Take a template and a background after seeing both, then undo. A program changes only the background, and the widgets stay. |
| HP6 | Upload a picture through the file picker: it is in the person's Drive, the desk shows it after a reload without reading it again, and moving it to Trash brings back the clean background. Glass turned off stays off with the next picture. |
| HP6 | Every built-in wallpaper and an unusually bright, dark and busy picture keep text at 4.5:1. Reduced transparency and forced colors show the quiet background. |
| HP6 | Dragging holds 60 frames a second on the reference machine with software rendering. An older computer and a phone are measured and recorded. |
| HP6 | Give one widget another color with the keyboard, then undo it. |
| HP6 | Ask the secretary for a calmer desk, then undo it. A request to change the brand color is declined with the reason. |
| HP7 | Without a model, choose a project to watch: the widget lists what changed in its tasks, files, meetings and approvals. Change one of them: the open page follows without a reload. |
| HP7 | Take away the person's access to one source: its part disappears, and neither its content nor its name remains. A part with an unknown kind, a writing capability, an address or markup is refused over HTTP and MCP. |
| HP7 | Meet the ending condition: the widget says so, leaves after a day and returns with undo. |
| HP8 | Write three requests in English and Simplified Chinese: each becomes a widget whose every figure equals its source. A mail that contains an instruction for the agent changes nothing. |
| HP8 | With nothing new, a wake calls no model. After a change in a cited source the sentence is written again, and until then it shows its time. |
| HP8 | Go through a day with an injected clock: a decision, the papers ten minutes before a meeting, the to-dos after it, and no tile in the evening. The tile stays while the pointer or focus is inside it, and the other widgets keep their order. |
| HP8 | A request that fits no part becomes a list with links, and only its number is recorded. |
