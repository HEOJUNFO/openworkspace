import type { useSession } from "@open-workspace/client-core/account";
import { callCapability } from "@open-workspace/client-core/capabilities";
import { useLocale, useT } from "@open-workspace/client-core/i18n";
import { displayTimeZone } from "@open-workspace/client-core/localization";
import type { ApprovalHubItem } from "@open-workspace/core/approvals";
import type { GroupDetail } from "@open-workspace/core/groups";
import { conversationRoute } from "@open-workspace/core/navigation";
import type { ProjectRecord } from "@open-workspace/core/projects";
import { addDays, calendarDays, instant } from "@open-workspace/intl/time";
import { useEffect, useState } from "react";
import { areaOffered } from "./offered";

interface Named { title: string; href: string }
const encode = encodeURIComponent;

/** What the page's search finds by name, one short list from each app under the person's own rights. Flows are files, so Drive's list has them. */
function readers(me: string | undefined, untitled: string, signal: AbortSignal) {
  const capability = <T>(id: string, input = {}) => callCapability<T>(id, input, { signal });
  return {
    async tasks(): Promise<Named[]> {
      const { items } = await capability<{ items: { id: string; title: string }[] }>("todos.item.list", { view: "all" });
      return items.map(({ id, title }) => ({ title, href: "#/tasks/item/" + encode(id) }));
    },
    async calendar(): Promise<Named[]> {
      const zone = displayTimeZone();
      const days = calendarDays(zone);
      const { occurrences } = await capability<{ occurrences: { calendar: string; event: string; recurrenceId: string; title: string; hidden?: boolean }[] }>(
        "calendar.event.list", { from: instant(days.start(days.today)), to: instant(days.start(addDays(days.today, 7))), timeZone: zone });
      return occurrences.filter(item => !item.hidden && item.event).map(item => ({
        title: item.title || untitled,
        href: "#/calendar?" + new URLSearchParams({ calendar: item.calendar, event: item.event, anchor: "1", occurrence: item.recurrenceId }),
      }));
    },
    async approvals(): Promise<Named[]> {
      const read = (view: string) => capability<{ items: ApprovalHubItem[] }>("approvals.hub.list", { view, state: "pending", limit: 50 });
      const [mine, sent] = await Promise.all([read("awaiting_me"), read("sent")]);
      return [...mine.items, ...sent.items].map(({ title, link }) => ({ title, href: link }));
    },
    async chat(): Promise<Named[]> {
      const rooms = await capability<{ id: string; name: string; people: { id: string; name?: string; state?: string }[] }[]>("chat.conversation.list");
      return rooms.map(room => ({
        title: room.name || room.people.filter(person => person.state !== "erased" && person.id !== me).map(person => person.name).filter(Boolean).join(", ") || untitled,
        href: "#" + conversationRoute(room.id),
      }));
    },
    async projects(): Promise<Named[]> {
      const { goals } = await capability<{ goals: ProjectRecord[] }>("projects.project.list", { state: "active", scope: "mine", limit: 200 });
      return goals.map(({ id, title }) => ({ title, href: "#/projects/p/" + encode(id) }));
    },
    async groups(): Promise<Named[]> {
      const groups = await capability<GroupDetail[]>("organization.group.browse", { filter: "my_groups" });
      return groups.map(({ id, name }) => ({ title: name, href: "#/groups/" + encode(id) }));
    },
  };
}
export type NamedApp = keyof ReturnType<typeof readers>;
type Names = Partial<Record<NamedApp, Named[]>>;

/** The lists, read once a search has begun. An app that does not answer adds nothing. */
export function useNames(session: ReturnType<typeof useSession>, searching: boolean) {
  const t = useT();
  const locale = useLocale();
  const [names, setNames] = useState<Names>({});
  const [loading, setLoading] = useState(true);
  useEffect(() => {
    if (!searching) return;
    const controller = new AbortController();
    const read = readers(session?.principal?.user.id, t("workbench.untitled"), controller.signal);
    const queue = (Object.keys(read) as NamedApp[]).filter(id => areaOffered(session, id));
    setLoading(true);
    async function next() {
      for (let id = queue.shift(); id && !controller.signal.aborted; id = queue.shift()) {
        const app = id;
        const rows = await read[app]().catch(() => []);
        if (!controller.signal.aborted) setNames(current => ({ ...current, [app]: rows }));
      }
    }
    void Promise.all([next(), next(), next()]).then(() => { if (!controller.signal.aborted) setLoading(false); });
    return () => controller.abort();
  }, [session, searching, t, locale]);
  return { names, loading };
}
