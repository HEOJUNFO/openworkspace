import { Suspense, useEffect, useState } from "react";
import { currentSession, sessionScope, useSession } from "@open-workspace/client-core/account";
import { callCapability } from "@open-workspace/client-core/capabilities";
import { SavedFileCover, useCover } from "@open-workspace/client-core/covers";
import { openFileDraft } from "@open-workspace/client-core/files/draft";
import { useT } from "@open-workspace/client-core/i18n";
import { useLiveEvents } from "@open-workspace/client-core/live";
import { Miniature } from "@open-workspace/client-core/Miniature";
import { can, contentRevision, type WorkspaceFile } from "@open-workspace/client-core/model";
import { download, useOfferedApp } from "@open-workspace/client-core/shell";
import { fileAsNow, readContent } from "@open-workspace/client-core/storage";
import { UserText } from "@open-workspace/client-core/text";
import { Button } from "@open-workspace/client-core/ui/Button";
import { CopyLinkButton } from "@open-workspace/client-core/ui/CopyLinkButton";
import { LoadingBar } from "@open-workspace/client-core/ui/LoadingBar";
import { IconButton } from "@open-workspace/client-core/ui/IconButton";
import { Download, ExternalLink, Mail, ProgressActivity, Reply } from "@open-workspace/client-core/ui/icons";
import { coverTargetFor, routes } from "@open-workspace/core/api";
import type { FileLabelSummary } from "@open-workspace/core/document-management";
import { portableSnapshot } from "@open-workspace/core/files";
import { conversationRoute, documentRoute } from "@open-workspace/core/navigation";
import { officeReviewCapabilities, type DocumentWorktree } from "@open-workspace/core/office-review";
import { AttachmentIcon, attachmentMeta } from "./AttachmentCards";

function OfficePreview({ file }: { file: WorkspaceFile }) {
  const cover = useCover(file);
  const preview = file.preview;
  const target = coverTargetFor(file);
  const whole = target?.whole || (target?.render === "pdf" && Boolean(cover && cover.width > cover.height));
  return <span className="cp-output-preview" data-whole={whole || undefined} aria-hidden>
    {cover && cover.revision === contentRevision(file) ? <img src={cover.url} alt="" style={target?.ownBackground ? { background: cover.edge } : undefined}/>
      : preview && !preview.startsWith("data:") ? <Miniature kind={file.kind} preview={preview}/>
      : <AttachmentIcon file={file} size={48}/>}
  </span>;
}

function Preview({ file }: { file: WorkspaceFile }) {
  if (file.kind !== "site" && file.kind !== "form") return <OfficePreview file={file}/>;
  return <span className="cp-output-preview" aria-hidden>
    <SavedFileCover module={file.kind === "site" ? "sites" : "forms"} id={file.id} protectedFile={file.protected}>
      <AttachmentIcon file={file} size={48}/>
    </SavedFileCover>
  </span>;
}

const changes = ["files.file.saved", "files.file.changed", "files.file.deleted", "authorization.access.*", "authorization.protection.*", "drive.label.*", "drive.file.label.*"];

// The single-file read omits labels. Check them before mounting a cached cover or
// using a saved excerpt. The draft only needs the reference when a preview is denied.
async function resolveOutput(id: string, scope: string) {
  const file = await fileAsNow(id);
  if (!file || file.trashedAt) return null;
  if (!file.protected && can(file, "canDownload")) {
    const labels = await callCapability<FileLabelSummary[]>("drive.file.label.list", { id }).catch(() => undefined);
    if (labels && !labels.some(({ rules }) => rules?.noDownload || (rules && "noPreview" in rules && rules.noPreview))) {
      return { scope, file, downloadable: true };
    }
  }
  return { scope, file: { ...file, preview: undefined }, downloadable: false };
}

// A worktree preview is private and short-lived. It must never enter the Drive
// thumbnail cache or fall back to the document's published preview or download.
function DraftPreview({ file, worktree }: { file: WorkspaceFile; worktree: string }) {
  const [failed, fail] = useState(false);
  if (failed) return null;
  return <span className="cp-output-preview" aria-hidden>
    <img alt="" loading="lazy" draggable={false} onError={() => fail(true)}
      src={routes.fileCover(encodeURIComponent(file.id)) + "?worktree=" + encodeURIComponent(worktree)}/>
  </span>;
}

async function resolveSavedOutput(id: string, scope: string, worktree?: string) {
  const output = await resolveOutput(id, scope);
  if (!output) return null;
  const branch = worktree ? await callCapability<DocumentWorktree>(officeReviewCapabilities.read, { id, worktree }) : undefined;
  if (worktree && (!branch || branch.id !== worktree || branch.file !== id || !branch.canRead)) return null;
  return { ...output, branch };
}

/** Only successful file-producing steps supply IDs. Resolve titles and covers under today's access. */
export function OutputFile({ id, worktree }: { id: string; worktree?: string }) {
  const t = useT();
  const session = useSession();
  const scope = sessionScope(session);
  const email = useOfferedApp("mail");
  const Picker = useOfferedApp("chat")?.conversationPicker;
  const [resolved, setResolved] = useState<Awaited<ReturnType<typeof resolveSavedOutput>>>();
  const [version, update] = useState(0);
  const [choosing, choose] = useState(false);
  const [saving, setSaving] = useState(false);
  const [failure, setFailure] = useState("");
  function refresh() {
    setResolved(undefined);
    setFailure("");
    choose(false);
    update(n => n + 1);
  }
  useLiveEvents(worktree ? [...changes, "office.worktree.*"] : changes, event => {
    if (event.type.startsWith("office.") && event.subject !== worktree && event.subject !== id) return;
    if (event.subject === id || !event.type.startsWith("files.")) refresh();
  }, refresh);
  useEffect(() => {
    if (!scope) return;
    let active = true;
    void resolveSavedOutput(id, scope, worktree).then(result => {
      if (active) setResolved(result);
    }, () => { if (active) setResolved(null); });
    return () => { active = false; };
  }, [id, scope, worktree, version]);
  if (resolved === null) return <span role="status">{t("copilot.output.unavailable")}</span>;
  if (!resolved || resolved.scope !== scope || resolved.file.id !== id) return <LoadingBar label={t("copilot.loading")}/>;
  const { file, branch } = resolved;
  if (branch?.state === "discarded") return <span role="status">{t("copilot.output.discarded")}</span>;
  if (branch && branch.state !== "merged") {
    const submitted = branch.state === "submitted";
    const status = branch.siblingConflict ? t("copilot.output.conflict") :
      submitted ? t("copilot.output.submitted") : t("copilot.output.draft");
    const href = submitted ? "#/copilot/approvals" : "#" + documentRoute(id) + "/worktree/" + encodeURIComponent(branch.id);
    return <div className="cp-output" data-kind={file.kind} data-review={branch.state}>
      <a className="cp-output-open" href={href} target="_blank" rel="noopener noreferrer">
        <span className="cp-output-heading">
          <AttachmentIcon file={file} size={24}/>
          <span className="cp-output-title"><strong><UserText>{file.name}</UserText></strong><small>{status}</small></span>
          <ExternalLink size={18} aria-hidden/>
        </span>
        {resolved.downloadable && <DraftPreview file={file} worktree={branch.id}/>}
      </a>
      {!submitted && branch.pendingChangeId && <div className="cp-output-actions">
        <Button variant="tonal" href="#/copilot/approvals">{t("copilot.reference.review")}</Button>
      </div>}
    </div>;
  }
  async function save() {
    if (saving || !scope || scope !== sessionScope(currentSession())) return;
    setSaving(true);
    setFailure("");
    try {
      // Drive can change while the card is visible. Recheck before reading any bytes.
      const latest = await resolveOutput(id, scope);
      if (scope !== sessionScope(currentSession())) return;
      if (!latest?.downloadable) {
        refresh();
        setFailure(t("copilot.output.denied"));
        return;
      }
      const content = await readContent(id);
      if (scope !== sessionScope(currentSession())) return;
      const { name, kind, importName } = latest.file;
      if (content instanceof Blob) download(content, importName ?? name);
      else if (content == null) setFailure(t("copilot.output.empty"));
      else download(new Blob([portableSnapshot(kind, name, content)], { type: "application/json" }), name + ".univer.json");
    } catch {
      setFailure(t("copilot.output.failed"));
    } finally {
      setSaving(false);
    }
  }
  // Sites and Forms keep their content outside portable Office snapshots.
  const downloadFile = resolved.downloadable && file.kind !== "site" && file.kind !== "form";
  const href = "#" + documentRoute(id);
  return <div className="cp-output ow-copy-target" data-kind={file.kind}>
    <a className="cp-output-open" href={href} target="_blank" rel="noopener noreferrer"
      aria-label={t("copilot.attachments.openFile", { name: file.name })}>
      <span className="cp-output-heading">
        <AttachmentIcon file={file} size={24}/>
        <span className="cp-output-title"><strong><UserText>{file.name}</UserText></strong>
          <small>{attachmentMeta(file, t("copilot.attachments.file"))}</small></span>
      </span>
      {resolved.downloadable && <Preview file={file}/>}
    </a>
    <CopyLinkButton name={file.name} url={"/" + href}/>
    {(downloadFile || email || Picker) && <div className="cp-output-actions">
      {downloadFile && <IconButton icon={saving ? ProgressActivity : Download} disabled={saving}
        label={t(saving ? "copilot.output.downloading" : "copilot.output.download")}
        aria-description={file.importName ?? (file.kind === "upload" ? file.name : file.name + ".univer.json")} onClick={() => void save()}/>}
      {email && <IconButton icon={Mail} label={t("copilot.output.email")} onClick={() => openFileDraft("/mail", file, resolved.scope)}/>}
      {Picker && <IconButton icon={Reply} className="cp-output-forward" label={t("copilot.output.chat")} onClick={() => choose(true)}/>}
    </div>}
    {failure && <div role="alert" className="cp-output-error">{failure}</div>}
    {choosing && Picker && <Suspense fallback={<LoadingBar placement="dialog"/>}>
      <Picker onClose={() => choose(false)} onFound={conversation => {
        choose(false);
        openFileDraft(conversationRoute(conversation), file, resolved.scope);
      }}/>
    </Suspense>}
  </div>;
}
