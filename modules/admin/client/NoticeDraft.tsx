import { createContext, useContext, useState, type ReactNode } from "react";
import type { NoticeChannel, NoticeRequest, NoticeView } from "@open-workspace/core/notification";

type Kind = "organization" | "group" | "person";
export interface Review { id: string; draft: NoticeRequest; audience: NoticeView["audience"]; digest: string; count: number; submission: string }

// The console is keyed by session and grants. Keep the draft and any unresolved submission together
// while visiting another Admin page. Returning to the editor always requires a fresh confirmation.
function useComposer() {
  const [kind, setKind] = useState<Kind>();
  const [uncertain, setUncertain] = useState<{ review: Review; missing: boolean }>();
  const [target, setTarget] = useState("");
  const [title, setTitle] = useState("");
  const [text, setText] = useState("");
  const [channels, setChannels] = useState<NoticeChannel[]>(["bell"]);
  const [urgent, setUrgent] = useState(false);
  const [busy, setBusy] = useState(false);
  const [failure, setFailure] = useState("");
  const [said, setSaid] = useState("");
  return {
    kind, setKind, uncertain, setUncertain,
    target, setTarget, title, setTitle,
    text, setText, channels, setChannels,
    urgent, setUrgent, busy, setBusy,
    failure, setFailure, said, setSaid,
  };
}

const ComposerContext = createContext<ReturnType<typeof useComposer> | undefined>(undefined);

export function NoticeDraftProvider({ children }: { children: ReactNode }) {
  const composer = useComposer();
  return <ComposerContext.Provider value={composer}>{children}</ComposerContext.Provider>;
}

export function useNoticeDraft() {
  const composer = useContext(ComposerContext);
  if (!composer) throw new Error("Notice editor must be inside the Admin console");
  return composer;
}
