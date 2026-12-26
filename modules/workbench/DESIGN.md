# Workbench design

## Registration

The server manifest makes the module known to the platform and the start page resolver. The client manifest registers a dashboard icon, requests the workspace shortcut row and opts into the existing start page choices. The Google launcher places Workbench first, with Admin alongside it when available. Slack keeps Workbench first on the rail by default. The lazy page uses PageSurface. This keeps the start page independent of interface packs, Sites and the personal secretary.

## Reads

Management responsibilities serves **notice**, **carry out** and **review**. It reads installed apps on demand with the current session and up to three concurrent reads. A failed read names the affected app. Navigation, focus, relevant live events and manual refresh re-evaluate the list. The desk reads pending access requests and the groups a person looks after for the mark on their link, without loading the management view. Both reads use the existing request decision check.

Groups and rooms require a management role. Calendars require management access to a non-primary shared calendar. Shared drives require access management at the drive root. Approval templates and flows use the server's per-item edit flag. Active projects use management access. Shared agents distinguish the responsible member and named maintainers from a broader administrative scope. The project and request lists link to their apps when a response reaches its limit. This view stores no grants or business settings. Each app checks its own target and all writes still use the original capabilities.

The names a search offers are read when somebody searches, at most three lists at a time, under the current session. An app that does not answer adds nothing. Workbench has no cross-user storage, no task model of its own and no server mutation besides the desk.

## The record of a person's work

`workbench.activity.list` takes a time interval in epoch milliseconds and source types and returns single facts, which the widget **Work rhythm** counts by day. `workbench.activity.summary` takes two dates in the caller's time zone, the second being the day after the last, and returns the first and the last day and, for each kind of work, the count and named items with their links. It exists for questions in words: an assistant should neither calculate instants nor look up the title of every id. Both serve **review**. HTTP, MCP, CLI and automation use the same implementation. The execution context supplies the actor and workspace. Existing event and audit repositories filter and paginate. The outbox supplies confirmed changes. Audit attribution excludes identified delegated agent work. Every resource is checked again under the caller’s current access through its owning capability. These reads create no activity table, snapshots or additional tracking events.

The worker and both capabilities use the same organization setting, `workspace.events.storageDays`. The server returns the effective number of days even when the client requests no event sources. It clips earlier timestamps and marks clipped reads partial. Increasing retention cannot recover deleted events. Beyond the shortest retention option, compare successful writes against retained events by request ID. Only explicit resource-bound audit facts can supplement missing events. A gap marks the affected source partial. See [decision 0123](../../docs/decisions/0123-activity-retention.md).

| Source | Facts | In a summary |
| --- | --- | --- |
| Tasks | Completion events, without skipped occurrences. A completion stays when the task is reopened, marked as such, and the widget leaves it out of the week's total. | Tasks that are still complete |
| Drive | Creation and edits of files the person can still open, without untouched starter files | One item per file. The edits of a file created in the period belong to its creation. |
| Chat | Messages the person posted, by conversation | One item per conversation, without any message text. A direct conversation is called by the others in it. |
| Approvals | Submission, decision and return | One item per request and action |

A summary is one page of what the secretary reads at a time, 2,400 tokens by its own estimate, which is some 25 to 35 names. With more, it had told people about the first nine tasks only. Tasks and approvals come first, and each earlier kind of work leaves room for at least one name of every later one, so that many files hide no task. Names are cut at 80 characters. Items of one name, such as new files without a title, are one line with their number. How many earlier items of a kind are left out is returned with it.

The secretary is offered the summary and the calendar with its first tools when somebody asks what they did in a period or wants a work report ([decision 0141](../../docs/decisions/0141-workbench-desk.md)). It answers from the record and says what is incomplete. A former address, `#/workbench?view=statistics`, opens the desk.

## Widget desk

The desk of [decision 0141](../../docs/decisions/0141-workbench-desk.md), at `#/workbench`, called **My work** in the interface. The grid, the saved arrangement, templates, backgrounds and the widgets of Notifications, Calendar, Tasks, Chat, Mail, Drive, Projects and the secretary are built. The rest of this section says which [step](PLAN.md#widget-desk) brings it. Each widget brings its own dates, so the page has no choice of a period. The desk serves **notice** and **decide**.

### Grid and sizes

The page has six columns. It uses four when the content area is narrower than 940 px. Rows are 92 px high with a gap of 14 px. On a phone the rows are square and the gap is 10 px.

| Size | Cells | Four columns | Purpose |
| --- | --- | --- | --- |
| Icon | 1×1 | 1×1 | One number or one state |
| Small | 2×2 | 2×2 | One thing and its action |
| Medium | 4×2 | 4×2 | Several things side by side |
| Large | 4×4 | 4×4 | Enough to finish the work here |
| Extra large | 6×4 | 4×6 | The overview across people, days or projects |

The arrangement is an ordered list. Each widget takes the first free place that fits, so the same list works for both column counts and there are no saved coordinates to repair.

### What each size shows

Two sizes of one widget must differ in the main drawing or in the actions. A size that would only repeat a smaller one is left out.

| Widget | Icon | Small | Medium | Large | Extra large |
| --- | --- | --- | --- | --- | --- |
| Decisions | How many wait | One decision, with its buttons | The figure in large type, the question, the next one | The evidence beside the figure, then the queue | One card for each decision, each with its buttons |
| Calendar | Date and how full the day is | Next event and a ribbon of the day | The next five days | Month, with today's free time between events | Week timetable |
| Chat | Who wrote | The latest message, reply | One message from each person | One conversation, reply | Conversations, messages and shared files |
| Tasks | Share done | The task to do now | Today, next week, later | Progress and the full list | |
| Mail | Unread count | The latest message, with reply, archive and mark as read | The latest three side by side | List and message | |
| Secretary | | One result to accept or redo | The running task and what waits | Today's actions with undo, and the draft | |
| Drive | | The file to continue | Recent files as pages | A wall of files | |
| Meet | Time of the next meeting | Time until it starts, who comes, join | | | |
| Flows | How many run | One flow and its current step | Several flows as lines with stops | | |
| Projects | The most urgent one | Progress of three | Where each stands between open questions and delivery | | Three months on a timeline |
| Notification statistics | Interruptions today | The day by hour | By hour and by app | By hour, by app and one suggestion | |
| Focus time | | Uninterrupted time left today, kept with one press | The working days ahead, each kept with one press | | |
| Work rhythm | | Twelve weeks as a heat map | The map and three totals; before anything is recorded, a sentence in their place | | |
| Colleagues' time | One clock | One colleague, awake or not | Four places | | |

The secretary and Drive have no icon size, because a count of finished work or files does not help anyone decide.

### Acting in a widget

A widget is where the work is finished when that takes one step. Three kinds of action follow the same rules everywhere:

- **Go to it.** A title opens the item itself, at its place in its app.
- **Settle it.** A decision, a reply to an invitation or a finished to-do is one press. The next one takes its place.
- **Adjust it.** A date, a time or a title is changed where it stands: from a menu, by typing over it, or by dragging in the timetable, which the menu also does without a pointer.

Every change calls the app's own capability with the person's rights, shows at once, names what happened and offers undo where the capability has a reversal. A refusal puts the widget back and gives the reason. `useWidgetAction` in `platform/client-core/src/desk.tsx` holds these rules, and the shared parts are in `widget-kit.tsx`. A reminder of one's own to-do belongs to Tasks and never counts as a decision.

### Contract

A module declares its widgets on the server and draws them in its client. The server has to know them to answer programs and to check an arrangement, so the declaration is in `ModuleManifest.widgets`, and `AppManifest.widgets` holds only the drawing.

```ts
// platform/core/src/desk.ts, in ModuleManifest.widgets
interface WidgetDeclaration {
  /** `<module>.<name>`. The arrangement stores it. */
  id: string;
  /** English. Translated in the app's messages as `<namespace>.widget.<name>.label` and `.description`. */
  label: string;
  description: string;
  sizes: readonly WidgetSize[];   // icon, small, medium, large, xlarge
  /** The size a widget has when it is added. */
  first: WidgetSize;
  /** Listed apart from the apps, such as work rhythm. */
  general?: true;
}

// platform/client-core/src/apps.ts, in AppManifest.widgets, by widget id
interface WidgetView {
  /** Loaded when the widget is on the desk or shown in the dialog. */
  View: ComponentType<WidgetProps>;
  /** The app's own when absent. */
  icon?: Icon;
}
interface WidgetProps {
  size: WidgetSize;
  columns: 4 | 6;
  /** On a phone: the same cells, less room in each. */
  compact: boolean;
  /** For the dialog: sample content. The view makes no request. */
  preview?: true;
}
```

A widget reads through its module's client with the caller's rights and shows its own loading, empty and failed states. `platform/client-core/src/desk.tsx` gives it the reading (again on live events, and when the person returns to a page left for two minutes), the time on the minute, and the retry. A widget that breaks is held back by a boundary of its own, and the others go on. At most four widgets make their first read at once, in the order they were drawn, so that a full desk does not hold up the page around it. A widget that has nothing to show can report it, and the next one takes the space.

### Saved arrangement

`workbench.desk.get` returns the arrangement, its background, its version, whether it is the default, in `available` the widgets that can be added now, and in `templates` the arrangements to start from. `workbench.desk.update` replaces the arrangement and takes the version it was based on. A stale version is refused as a conflict that names the current one, so that two windows do not overwrite each other. `workbench.desk.restore` returns to an earlier version, or to the default with version 0, and is the capability that reverses `update`. Each change publishes `workbench.desk.changed` with the new version, to the person alone. An open page follows it, except while a widget is held.

The value is the user-scope setting `workbench.desk.widgets`, kept for each organization a person belongs to. It holds the widgets in order, each with its id and size, at most 40, each once, the name of the background, the Drive file of the person's own picture, and `glass` only when the person turned it off. A value saved as a list alone, before there were backgrounds, stands on the clean one. An `update` without `backdrop`, `picture` or `glass` keeps them, and one with `picture` alone also stands on it. A widget whose app is missing, turned off or not offered stays in the list without being drawn, and returns with the app to its place. A size the widget no longer offers falls back to its first size. Colors join by addition in HP6.

The person's agent works with these capabilities as that person, so the secretary can already arrange the desk, and `restore` takes it back.

Every person begins with the first template on the clean background. Adding an app later does not change a saved arrangement.

### Templates

| Template | For | First in it |
| --- | --- | --- |
| Everyday | Anyone; the default | Decisions, the next event, the secretary and mail, tasks, projects, messages, a file |
| Lead | People many others wait for | The large decision with its evidence, then the projects |
| Project | Product and project work | Every project on a timeline |
| People | Sales, support and people teams | A conversation in full, then the next meeting |
| Full calendar | Days of meetings | The week's timetable and the time left around it |
| Maker | Design and engineering | Uninterrupted time and one's own list |
| Quiet | Those who want little | A list, the next event, uninterrupted time and the last file, with a few numbers between them |

A template is a list of widgets like any arrangement, in [desk-templates.ts](server/desk-templates.ts). Its sizes fill whole rows, so that no desk starts with a hole. The secretary, which needs a model, and mail, which needs a mailbox, share a row, so that a desk without both is as whole. The server leaves out widgets of apps that are off. Taking a template is one `update`, and undo brings back what was there. The template is a start and leaves no mark: later changes to it reach nobody's desk.

**Templates and background** in edit mode opens both choices beside a whole desk drawn from the widgets' own sample content, on the background it will have. Nothing is saved before **Use this**. The first template on the clean background is the default itself, so choosing it restores the default.

### Changing the arrangement

**Edit layout** shows the handles. A mouse moves a widget at once. A finger holds it for 260 ms first, so that a swipe over the desk still scrolls. The corner changes the size in the steps the widget offers. While a widget is held the others make room, the page scrolls near its edges, and Escape puts everything back.

Each widget also has a menu with its sizes, move earlier, move later and remove, outside edit mode too, which meets WCAG 2.5.7. In edit mode a focused widget moves with the arrow keys, changes its size with plus and minus and leaves with Delete. Each step is announced to screen readers. Removing a widget and restoring the default offer undo, and touch nothing in the app. The dialog for adding shows each widget in each of its sizes with sample content, first the apps and then the general widgets.

A change shows at once and is saved behind it. When the save is refused because the desk was changed elsewhere, the page shows that desk and says so.

### Background and color

The quiet background, called **Clean**, seven built-in pictures and a person's own picture are built. Widget colors are HP6.

| Who | Controls | Reaches |
| --- | --- | --- |
| Organization | Mark and brand color | Everyone |
| Interface pack | Style and place of the top bar and the rail | Everyone who uses the pack |
| Person | Background, light or dark, widget colors and arrangement | Only their own page |

The quiet background is one flat color between the pack's surface and its container surface, and the cards are opaque. Widgets keep to four sizes of type and flat colors, without gradients, glows or tilted pages, and leave out lines that say nothing about the work. Colors come from app icons, events, people, files and progress, so each one says something. Widget colors follow the app, or are taken from the wallpaper, or are left out, or are chosen for one widget.

A picture is painted inside the content area and stays in place while the page scrolls. The built-in ones are wide scenes toned pale, so that color still comes from the widgets. They are CC0, are listed in [licenses](../../docs/licenses.md) and are fetched only when chosen or previewed. The arrangement stores a name from `deskBackdrops` and at most the id of one Drive file, never an address. A veil in the surface color, strongest behind the header and stronger throughout in the dark theme, keeps text readable. Forced colors and a request for more contrast show the quiet background.

Cards are opaque. **Frosted glass** lets them show a little of the picture, 38% in the light theme and 30% in the dark one. That part is first lifted toward the card's brightness, darkened in the dark theme, and made a little more colorful, so that more light passes and the text on it keeps its contrast. It comes with every picture until the person turns it off, which then holds for the next picture too. It is one switch for the whole desk, stored beside the background, and has no effect on the clean one. Each card holds a picture of about 2 KB that was blurred when it was made, standing still where the background has it, so nothing is blurred while a widget moves. Dragging in the built-in Chrome of an Apple M3 Pro on 2026-12-25 held 60 frames a second with the GPU and 59.8 with software rendering. Older computers and phones have not been measured. Solid cards stay solid, and reduced transparency turns the glass off.

**A person's own picture is a file in Drive.** **My picture** opens the shared file picker with its upload tab, as Mail and Chat do. `workbench.upload.prepare` gives the folder uploads go to, *Workbench / Backgrounds* in the person's language. The desk names the file and copies nothing on the server, so the file keeps its owner, sharing, versions, storage quota and Trash. Refused: a copy handled like an avatar, a second store with rules of its own. `update` accepts a JPEG, PNG or WebP upload of up to 16 MB, the limit Google Meet publishes for backgrounds, that is not protected and that the person may download, because showing it hands over its bytes. `workbench.desk.get` gives `pictureVersion` only while the person can read the file. Without it the desk shows the clean background and keeps the reference, so a file taken out of Trash is back at once.

The browser reads the file once, since Drive records each reading as a download and lets nothing cache it. It keeps a JPEG of at most 2560 px, a blurred picture of 160 px for the glass, and two measures of brightness in IndexedDB ([own-store.ts](client/desk/own-store.ts)). The copy is for one person in one organization. It is deleted when someone else signs in or the person signs out, when they change the organization, and when the desk no longer names a picture they can read. A new version of the file is read again.

The light theme veils every picture alike. In the dark theme the veil follows the picture's average brightness, from 35% for a night sky to 78% for a snowfield. A glass card keeps 62% of its own surface, and up to 82% over a dark picture, so that it looks clean and the faintest text on it stays above 4.5:1 ([own.ts](client/desk/own.ts)). A wallpaper that changes every day is open.

Packs gain two groups of tokens: the quiet tint, and the fill, edge, highlight and shadow of translucent cards. The contrast check of the packs covers both.

### Data of the widgets

| Widget | Source | Missing today |
| --- | --- | --- |
| Decisions | `notifications.attention.list` and `notifications.attention.act`. Items that require detail open in the Detail Panel instead. The item's `question`, `figure` and `because` fill the large type | |
| Notification statistics | The caller's own attention items: app, time, `presentedAt`, `popupSuppressed`, `openedAt`, with `notifications.attention.summary`: counts by hour and app for up to 31 days, only for the caller | |
| Suggestion in notification statistics | `notifications.attention.mutekind`, which can be undone in the preferences | |
| Focus time | The events of the days ahead against the working hours. Keeping time makes a `focusTime` event | |
| Work rhythm | `workbench.activity.list` within the retention period. Days beyond it stay empty and are named as such | |
| Colleagues' time | The directory's `timeZone`, and working hours from free and busy where the calendar is shared | |
| Other widgets | The module's existing queries | |
| Watches | The queries named in their parts, each with the caller's rights | `workbench.watch.*` and the shared part contract |

`notifications.attention.metrics` is unsuitable here. It is an aggregate for administrators with a minimum group size, and it answers no question about one person.

### The secretary

The secretary reads and changes the desk through the three capabilities, as the person's agent. It can arrange widgets and sizes, take a template and choose a built-in background and the glass, and with HP6 colors. Brand and pack stay out of its reach. It says what it changed and offers undo. Arranging a person's own desk affects only that person, so the default autonomy level "For me" (WSA-011) allows it.

### Watching a concern

HP7 and HP8.

A person writes what to watch, on the page or in the dialog for adding: "keep an eye on the Globex deal", "who still has to agree to the new homepage", "where did this quarter's budget go". The result is a **watch**, a widget about one concern instead of one app.

```ts
interface Watch {
  id: string;
  title: string;
  /** The project, files, people, threads and events it is about. */
  subjects: ResourceRef[];
  parts: Part[];
  /** When it leaves the desk. A condition over a source where one exists, otherwise words for the agent to judge, as in WSA-027. */
  until: Condition;
}

interface Part {
  kind: PartKind;
  /** The query that fills it. Absent for a sentence. */
  source?: { capability: string; input: unknown; select: string };
  /** Only for a sentence: the text, what it rests on and when it was written. */
  sentence?: { text: string; cites: ResourceRef[]; at: string };
}
```

1. **Finding.** The secretary searches with the person's rights and shows what it found while it works.
2. **Composing.** It returns subjects, parts and a condition. The server validates them against the schema and refuses unknown kinds, capabilities that write, and sources the person cannot read. It accepts no markup, address or handler, as `visual()` does today.
3. **Placing.** The widget appears after the first tile with an undo. Each size takes the first parts that fit it, in an order fixed for each kind, so the model has no say in the layout.
4. **Refreshing.** Figures, lists and steps are read from their source when the widget is shown and when a live event arrives. No model is involved. A sentence is written again only on a proactive wake that found a change in what it cites. Until then it carries the time it was written.
5. **Ending.** When the condition holds, the widget says so for one day and leaves. Undo brings it back.

`workbench.watch.{create,get,update,remove}` serve the page, MCP, the command line and flows, and `workbench.watch.changed` tells the desk. Content read from mail, files and messages is data and never an instruction (WSA-030). Each widget names its sources, and each source opens.

### Parts

| Part | Shows | In `visual.ts` today |
| --- | --- | --- |
| Sentence | One conclusion with its sources | |
| Number | An amount, a count or a countdown, and the change since the last version | `metrics` |
| Bars | Several things by size | `bar` |
| Trend | A value over time, its limit and where it is heading | `line` |
| Ring | A share that is done | `progress` on an item |
| List | What to do or answer, each with one action | `details` |
| Day bars | Who is free when | |
| Steps | How far a process has come | `timeline`, without a current step |
| People | Who agreed and who has not | |
| File | The page itself | `gallery` |
| Before and after | What changed | |
| Small table | A roster, or figures by month | |

An action on a part is an existing capability with its own confirmation. A part never defines a new one.

In a trial with 24 requests written for this design, 22 fitted. A map of suppliers and an organization chart did not. A request that fits no part becomes a list with links. A special page for one occasion is made in Sites, and the desk holds its entry. The number of requests without a fitting part is counted without their text, which shows whether a part is missing.

### The first tile through the day

HP8, with decisions as the first tile from HP4.

The first tile takes the first of these that applies. The rules need no model.

1. An item with priority P0.
2. A meeting that starts within ten minutes: the time left, the open question and the papers. They come from `copilot.meetingprep.*`, or from the event's attachments without a model.
3. A meeting that has just ended and has to-dos waiting for confirmation.
4. The next pending decision.
5. Nothing: the tile leaves and the next widgets move up in order.

The secretary may move an item by one priority level and has to show the reason, as ATT-BP-002 allows. The tile says why it is there and always offers the way to the pending decisions. It does not change while the pointer or the focus is inside it. Every other widget keeps its place in the person's order.

### Nothing to show

| Case | What the widget does |
| --- | --- |
| Nothing there today | Says so and names what comes next. A widget with nothing to say reports `onEmpty` |
| Not used yet | The same drawing as an outline, with one action |
| Not connected | Says what is missing and connects it in one step. A member who may not connect it is told who can |
| Cannot be read now | Keeps the last content and reads again on the next change, or when the person returns to the page. A widget that never had content says so and offers a retry. Marking old content with its time is not built yet |

No widget draws a chart of zeros or fills itself with sample data. On the first day the desk shows only widgets with a first action. The others wait behind one outlined tile that names them, and each appears once it has content.

### Without a model

`modelsConfigured` in `GET /workspace-api/session` decides (NOM-BP-001).

| Matter | Without a model | A model adds |
| --- | --- | --- |
| First tile and priorities | The fixed rules above | One level up or down with a reason |
| Watching | Choose a project, file or person. A fixed recipe for each kind reads its tasks, files, meetings and approvals | A request in words, and content nobody linked |
| Conclusion | Absent. The widget lists what changed and when | A sentence with its sources |
| Secretary's widget, the field for requests, drafted replies | Absent, and other widgets take the space | Present |
| All other widgets | The same | The same |

Members see no notice about the missing model. Administrators find the setup in Admin.

### Open

- Should an organization set the desk new members begin with? Proposed: not now. The shipped default works without setup, and there is no request that needs the setting.
- Requirement ids for the desk are assigned by the owner of the requirements.
