import { isSuiteEnabled, type useSession } from "@open-workspace/client-core/account";
import { appById, turnedOff } from "@open-workspace/client-core/apps";

/** Whether this person's organization has the app on. */
export function areaOffered(session: ReturnType<typeof useSession>, id: string) {
  const entry = appById(id);
  return !!entry && entry.state !== "planned" && !turnedOff(entry, session?.servicesOff)
    && (!entry.requiresSuite || isSuiteEnabled(session, entry.requiresSuite));
}
