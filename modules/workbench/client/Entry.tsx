import { callCapability } from "@open-workspace/client-core/capabilities";
import { useT } from "@open-workspace/client-core/i18n";
import { Button } from "@open-workspace/client-core/ui/Button";
import { Users } from "@open-workspace/client-core/ui/icons";
import type { GroupDetail } from "@open-workspace/core/groups";
import { useEffect, useState } from "react";
import { groupsWaiting, pendingAccess } from "./responsibilities";

/** The quiet way from the desk to the responsibilities. A narrow header shows its symbol alone; the name stays readable to assistive technology. */
export function ManagementEntry({ waiting }: { waiting: boolean }) {
  const t = useT();
  const label = t("workbench.manage.title");
  return <Button href="#/workbench?view=management" icon={Users} className="wb-entry" title={label}>
    <span>{label}</span>
    {waiting && <span className="wb-duty-indicator" role="img" aria-label={t("workbench.manage.pending")}/>}
  </Button>;
}

/** Whether someone waits for this person's decision, for the mark on the management entry. A source that does not answer adds none. */
export function useWaitingForMe(requests: boolean, groups: boolean) {
  const [waiting, setWaiting] = useState(false);
  useEffect(() => {
    const controller = new AbortController();
    const { signal } = controller;
    const found = (answer: boolean) => { if (answer && !signal.aborted) setWaiting(true); };
    setWaiting(false);
    if (requests) void pendingAccess(signal).then(({ pending }) => found(pending.length > 0), () => {});
    if (groups) void callCapability<GroupDetail[]>("organization.group.browse", { filter: "my_groups" }, { signal })
      .then(mine => found(groupsWaiting(mine)), () => {});
    return () => controller.abort();
  }, [requests, groups]);
  return waiting;
}
