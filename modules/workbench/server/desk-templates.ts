import type { DeskTemplate, DeskWidget, WidgetSize } from "@open-workspace/core/desk";

/*
 * The desks to start from. Each is made for one way of working and fills its rows on the six columns, so that it looks
 * finished the moment it is taken. Mail waits for a mailbox and the secretary for a model: together they take a row of
 * their own, so that the desk is as whole for a team that has neither.
 */

const sizes: Record<string, WidgetSize> = { i: "icon", s: "small", m: "medium", l: "large", x: "xlarge" };
const desk = (text: string): DeskWidget[] => text.trim().split(/\s+/).map(entry => {
  const [widget, size] = entry.split(":");
  return { widget, size: sizes[size] };
});

export const deskTemplates: readonly DeskTemplate[] = [{
  id: "everyday", label: "Everyday", description: "A little of everything: what waits for you, the day, people and files.",
  widgets: desk(`notifications.decisions:m calendar.agenda:s copilot.secretary:m mail.inbox:s todos.tasks:m projects.progress:s chat.messages:l calendar.focus:s drive.recent:s`),
}, {
  id: "lead", label: "Leading", description: "For those others wait for: decisions first, then the state of the projects.",
  widgets: desk(`notifications.decisions:x copilot.secretary:m mail.inbox:s projects.progress:m calendar.agenda:s chat.messages:m calendar.focus:s`),
}, {
  id: "project", label: "Projects", description: "For product and project work: how the projects stand, what is next, and the files.",
  widgets: desk(`projects.progress:x todos.tasks:m calendar.agenda:s notifications.decisions:s chat.messages:s drive.recent:s`),
}, {
  id: "people", label: "Conversations", description: "For sales, support and people teams: chat and mail large, with the next meeting beside them.",
  widgets: desk(`chat.messages:x mail.inbox:m copilot.secretary:s calendar.agenda:s todos.tasks:s notifications.decisions:s drive.recent:m calendar.focus:s`),
}, {
  id: "week", label: "Full calendar", description: "For days full of meetings: the week as a timetable, with what each day still has room for.",
  widgets: desk(`calendar.agenda:x calendar.focus:m todos.tasks:s notifications.decisions:m chat.messages:s`),
}, {
  id: "maker", label: "Making", description: "For design and engineering: time without meetings first, your own work large, the rest small.",
  widgets: desk(`calendar.focus:m calendar.agenda:s todos.tasks:l chat.messages:s projects.progress:s drive.recent:m notifications.decisions:s`),
}, {
  id: "quiet", label: "Quiet", description: "Your list, the next meeting and the file you were in. The rest is a few numbers.",
  widgets: desk(`todos.tasks:l calendar.agenda:s notifications.decisions:i chat.messages:i projects.progress:i notifications.statistics:i calendar.focus:m drive.recent:s`),
}];
