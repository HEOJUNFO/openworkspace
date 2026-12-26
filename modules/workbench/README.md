# Workbench

[Design](DESIGN.md) · [Acceptance](PLAN.md) · [Start page](../../docs/roadmap.md)

**Management responsibilities** opens `#/workbench?view=management`. Filter the resources you manage and follow a link to the original app. The side panel shows requests awaiting your response, group moderation and shared agents whose responsible member is inactive. Only callers with administrative access get a link to Admin.

Workbench is an optional start page at `#/workbench` and opens on **My work**, a page of widgets each person arranges for themselves ([decision 0141](../../docs/decisions/0141-workbench-desk.md)). Choose **Edit layout** to drag widgets, pull a corner to change the size, add or remove them. Each widget's menu does the same without dragging. **Templates and background** offers seven desks to start from and eight backgrounds, shown on a whole desk before anything changes. Widgets are for working in: approve, reply, move a meeting or finish a to-do where it stands, with undo. Programs and the personal secretary use `workbench.desk.get`, `workbench.desk.update` and `workbench.desk.restore`. [How a module adds a widget](../../docs/guides/extending.md#a-widget-on-the-workbench-desk).

An administrator can select Workbench in Account → Start page for the organization or a group. Members can choose it in Settings when personal selection is allowed. Installing the module leaves current defaults and saved links intact.

**What did I do this week?** is a question for the personal secretary, which answers from the person's own record: tasks completed, files, approvals and chats, with counts and links ([`workbench.activity.summary`](DESIGN.md#the-record-of-a-persons-work)). The widget **Work rhythm** shows the last twelve weeks and this week's numbers without a model. With a secretary, choosing the numbers opens the composer with that question, ready to edit and send. Admin → Server → Work activity retention sets how far back the record goes for each organization: 30, 90, 180 or 365 days, 90 by default.

The field at the top is the [workspace search](../../docs/ui/drive.md#searching-inside-files-across-the-workspace). Open Advanced search to browse by file type without typing a keyword. Matching names include visible Drive files and folders, groups, approvals and conversations. If workspace search is unavailable, the same page lists tasks, events, approvals, conversations, projects, groups and files by name. On the responsibilities page it filters the list.

| | |
| --- | --- |
| Requirements | HOME-001 to HOME-004, MOD-01, GLB-021 |
| Depends on | Core, client-core, server-core and intl |
| Today | The app and its start page registration are available, and Workbench opens on **My work**. A widget is omitted if its app is absent or disabled. **My work** has its grid, its saved arrangement, seven templates, seven pictures, a picture of the person's own from Drive, and the widgets of Notifications (decisions, statistics), Calendar (agenda, to-dos, focus time), Chat, Mail, the secretary, Drive, Projects and work rhythm, each used where it stands. |
| Next | Widgets for Meet and Flows, and colleagues' time: [steps](PLAN.md#widget-desk). |
