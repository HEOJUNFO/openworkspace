import { focusAdminReview } from "@open-workspace/client-core/surface";
import { useSession } from "@open-workspace/client-core/account";
import { useNoticeDraft, type Review } from "./NoticeDraft";
import { ImpactDialog } from "./ImpactDialog";
import { PeopleSelect } from "@open-workspace/client-core/people/PeoplePicker";
import { PersonChip } from "@open-workspace/client-core/people/PersonCard";
import { displayFormats } from "@open-workspace/client-core/localization";
import { displayDate } from "@open-workspace/client-core/model";
import { useCallback, useEffect, useRef, useState, type FormEvent } from "react";
import { callCapability as capability, CapabilityRefusal } from "@open-workspace/client-core/capabilities";
import { useLocale, useT } from "@open-workspace/client-core/i18n";
import { errorText } from "@open-workspace/client-core/shell";
import { LoadingBar } from "@open-workspace/client-core/ui/LoadingBar";
import type { NoticeChannel, NoticeRequest, NoticeView } from "@open-workspace/core/notification";
import "./mail.css";

/*
 * Directory › Notices (K3): an administrator writes a notice once, for everyone
 * in the organization, a group or one person, chooses where it shows (the bell, phones, mail) and sends it; each
 * person gets it within words of their own language. Below, the notices sent, newest first, with how far each got.
 * The notifications module has the capabilities that send and list notices; the people and the groups are the
 * directory's.
 */

interface Member { userId: string; name: string; email?: string; role: string; state: string }
interface Group { id: string; name: string }
const CHANNELS: NoticeChannel[] = ["bell", "push", "mail"];

function matchesSubmission(notice: NoticeView, review: Review) {
  if (!notice || notice.id !== review.id || notice.title !== review.draft.title || notice.text !== review.draft.text) return false;
  return notice.state === "sending" || notice.state === "failed"
    || (notice.state === "sent" && Number.isInteger(notice.recipients));
}

/** Directory › Notices. */
export default function Notices() {
  const t = useT();
  const locale = useLocale();
  const [members, setMembers] = useState<Member[]>([]);
  const [groups, setGroups] = useState<Group[]>([]);
  const [notices, setNotices] = useState<NoticeView[]>();
  const workspace = useSession()?.principal?.workspace;
  const {
    kind, setKind, uncertain, setUncertain,
    target, setTarget, title, setTitle,
    text, setText, channels, setChannels,
    urgent, setUrgent, busy, setBusy,
    failure, setFailure, said, setSaid,
  } = useNoticeDraft();
  const [review, setReview] = useState<Review>();
  const previewButton = useRef<HTMLButtonElement>(null);
  const sending = useRef(false);
  const when = (at: number) => displayDate(at, locale, { dateStyle: "medium", timeStyle: "short" });

  const load = useCallback(() => capability<{ notices: NoticeView[] }>("notifications.notice.list", { limit: 50 })
    .then((answer) => setNotices(answer.notices), (error: unknown) => setFailure(errorText(error))), []);
  useEffect(() => {
    void load();
    void capability<Member[]>("organization.member.list").then((found) => setMembers(found.filter((member) => member.state === "active")), () => undefined);
    void capability<Group[]>("organization.group.list").then(setGroups, () => undefined);
  }, [load]);
  // A notice still being sent is looked at again until it is.
  useEffect(() => {
    if (!notices?.some((notice) => notice.state === "sending")) return;
    const timer = window.setTimeout(() => void load(), 1_500);
    return () => window.clearTimeout(timer);
  }, [notices, load]);

  const toggle = (channel: NoticeChannel, on: boolean) => setChannels((current) => on ? CHANNELS.filter((entry) => entry === channel || current.includes(entry)) : current.filter((entry) => entry !== channel));
  const ready = kind && title.trim() && text.trim() && channels.length && (kind === "organization" || target);

  function channelNames(channels: readonly NoticeChannel[]) {
    const labels = channels.map((channel) => t(`admin.notices.channel.${channel}`));
    return displayFormats()?.list(labels) ?? labels.join(", ");
  }

  async function preview(event: FormEvent) {
    event.preventDefault();
    if (!kind || !ready || busy || uncertain || review) return;
    setBusy(true);
    setFailure("");
    setSaid("");
    try {
      const draft: NoticeRequest = {
        audience: kind === "organization" ? { kind } : { kind, id: target }, title: title.trim(), text: text.trim(), channels, urgency: urgent ? "high" : "normal",
      };
      const snapshot = await capability<Omit<Review, "draft">>("notifications.notice.preview", draft);
      if (!snapshot.id || !snapshot.digest || !snapshot.submission || !snapshot.count) throw new Error(t("admin.notices.uncertain"));
      const current = snapshot.audience;
      if (current?.kind !== kind || (current.kind !== "organization" && current.id !== target)) throw new Error(t("admin.notices.uncertain"));
      const name = current.name;
      if (current.kind === "group" && name) {
        setGroups(list => list.map(group => group.id === current.id ? { ...group, name } : group));
      }
      if (current.kind === "person" && name) {
        setMembers(list => list.map(person => person.userId === current.id ? { ...person, name } : person));
      }
      setReview({ draft, ...snapshot });
    } catch (error) { setFailure(errorText(error)); }
    finally { setBusy(false); }
  }

  function received(notice: NoticeView) {
    setUncertain(undefined);
    setFailure("");
    if (notice.state === "failed") {
      setFailure(notice.detail || t("admin.notices.state.failed"));
      return;
    }
    setSaid(notice.state === "sent" ? t("admin.notices.state.sent", { count: notice.recipients ?? 0 }) : t("admin.notices.sent"));
    setKind(undefined);
    setTarget("");
    setTitle("");
    setText("");
    setChannels(["bell"]);
    setUrgent(false);
  }

  // A recent notice with the same title is not evidence that this submission went through.
  async function reconcile(submission: Review) {
    setBusy(true);
    setFailure("");
    setUncertain({ review: submission, missing: false });
    try {
      const result = await capability<{ notices: NoticeView[] }>("notifications.notice.list", { id: submission.id });
      const match = result.notices.find(item => matchesSubmission(item, submission));
      if (match) received(match);
      else if (!result.notices.length) setUncertain({ review: submission, missing: true });
    } catch (error) { setFailure(errorText(error)); }
    finally {
      await load();
      setBusy(false);
    }
  }

  async function send() {
    if (!review || busy || sending.current) return;
    sending.current = true;
    setBusy(true);
    setFailure("");
    setUncertain(undefined);
    try {
      const notice = await capability<NoticeView>("notifications.notice.send", {
        ...review.draft, expectedReview: review.digest,
      }, { idempotencyKey: review.submission });
      if (!matchesSubmission(notice, review)) return await reconcile(review);
      received(notice);
    } catch (error) {
      if (!(error instanceof CapabilityRefusal) || error.code === "internal") return await reconcile(review);
      setFailure(errorText(error));
    } finally {
      sending.current = false;
      setReview(undefined);
      setBusy(false);
    }
    await load();
  }

  const draftRecipient = kind === "organization" ? t("admin.notices.everyone")
    : kind === "group" ? groups.find(group => group.id === target)?.name
    : kind === "person" ? members.find(person => person.userId === target)?.name : undefined;
  const recipient = !review ? "" : review.audience.kind === "organization" ? t("admin.notices.everyone")
    : review.audience.name ?? review.audience.id;
  const audience = (notice: NoticeView) => notice.audience.kind === "organization" ? t("admin.notices.everyone")
    : t(`admin.notices.audience.${notice.audience.kind}`, { name: notice.audience.name ?? notice.audience.id });
  return <>
    <h1>{t("admin.notices.title")}</h1>
    <p className="ad-lead">{t("admin.notices.lead")}</p>
    <form className="om-form" aria-label={t("admin.notices.write")} onSubmit={(event) => void preview(event)}>
      <fieldset disabled={busy || Boolean(review || uncertain)} className="ad-compose">
      <fieldset>
        <legend ref={focusAdminReview} tabIndex={-1}>{t("admin.notices.to")}</legend>
        {(["organization", "group", "person"] as const).map((entry) => <label key={entry} className="ad-switch">
          <input type="radio" name="notice-audience" checked={kind === entry} onChange={() => { setKind(entry); setTarget(""); }}/>
          {t(`admin.notices.kind.${entry}`)}
        </label>)}
      </fieldset>
      {kind === "group" && <label className="ad-field">{t("admin.notices.group")}
        <PeopleSelect label={t("admin.notices.group")} className="ad-input" required value={target}
          groups={groups} empty={t("admin.notices.chooseGroup")} onChange={setTarget}/>
      </label>}
      {kind === "person" && <label className="ad-field">{t("admin.notices.person")}
        <PeopleSelect label={t("admin.notices.person")} className="ad-input" required value={target}
          members={members} empty={t("admin.notices.choosePerson")} onChange={setTarget}/>
      </label>}
      <label className="ad-field">{t("admin.notices.subject")}
        <input className="ad-input" required maxLength={200} value={title} onChange={(event) => setTitle(event.target.value)}/>
      </label>
      <label className="ad-field">{t("admin.notices.text")}
        <textarea className="ad-input" required maxLength={5000} value={text} onChange={(event) => setText(event.target.value)}/>
      </label>
      <p className="ad-hint">{t("admin.notices.language")}</p>
      <fieldset>
        <legend>{t("admin.notices.where")}</legend>
        {CHANNELS.map((channel) => <label key={channel} className="ad-switch">
          <input type="checkbox" checked={channels.includes(channel)} onChange={(event) => toggle(channel, event.target.checked)}/>
          {t(`admin.notices.channel.${channel}`)}
        </label>)}
      </fieldset>
      {channels.includes("mail") && <p className="ad-hint">{t("admin.notices.mailNote")} <a href="#/admin/p/outbound.settings">{t("admin.notices.mailSettings")}</a></p>}
      <label className="ad-switch"><input type="checkbox" checked={urgent} onChange={(event) => setUrgent(event.target.checked)}/>{t("admin.notices.urgent")}</label>
      </fieldset>
      <div className="om-actions">
        <span>{draftRecipient ?? t("admin.notices.choose")} · {channelNames(channels)} · {t(urgent ? "admin.notices.urgent" : "admin.notices.normal")}</span>
        <button ref={previewButton} type="submit" className="ad-button primary" disabled={busy || !ready || Boolean(uncertain || review)}>{t("admin.notices.preview")}</button>
      </div>
      {uncertain && <p role="alert">{t("admin.notices.uncertain")}
        <button type="button" className="ad-button" disabled={busy} onClick={() => void reconcile(uncertain.review)}>{t("admin.review.reload")}</button>
        {uncertain.missing && <button type="button" className="ad-button" disabled={busy} onClick={() => setReview(uncertain.review)}>{t("admin.notices.preview")}</button>}
      </p>}
      {failure && <p className="ad-error" role="alert">{failure}</p>}
      {said && <p className="ad-message" role="status">{said}</p>}
    </form>

    {review && <ImpactDialog title={t("admin.review.title", { name: workspace?.name ?? t("admin.notices.title") })}
      action={t("admin.notices.confirm", { name: review.audience.kind === "organization" ? (workspace?.name ?? "") + " · " + recipient : recipient })}
      busy={busy} onCancel={() => { setReview(undefined); requestAnimationFrame(() => previewButton.current?.focus()); }} onConfirm={() => void send()}>
      <p>{recipient} · {t("admin.notices.count", { count: review.count })} · {channelNames(review.draft.channels)} · {t(review.draft.urgency === "high" ? "admin.notices.urgent" : "admin.notices.normal")}</p>
      <strong>{review.draft.title}</strong>
      <p className="ad-notice-body">{review.draft.text}</p>
      <p>{t("admin.notices.irreversible")}</p>
    </ImpactDialog>}
    <section className="ad-section" aria-labelledby="nt-sent">
      <h2 id="nt-sent">{t("admin.notices.list")}</h2>
      {!notices && <LoadingBar label={t("admin.loading")}/>}
      {notices && !notices.length && <p className="ad-message">{t("admin.notices.none")}</p>}
      {notices && notices.length > 0 && <table className="ad-table ad-records" aria-labelledby="nt-sent">
        <thead><tr>
          <th>{t("admin.notices.subject")}</th><th>{t("admin.notices.to")}</th><th>{t("admin.notices.where")}</th>
          <th>{t("admin.notices.by")}</th><th>{t("admin.notices.when")}</th><th>{t("admin.notices.state")}</th>
        </tr></thead>
        <tbody>{notices.map((notice) => <tr key={notice.id}>
          <td className="ad-record-title">{notice.title}{notice.urgency === "high" && <p className="ad-hint">{t("admin.notices.urgent")}</p>}</td>
          <td data-label={t("admin.notices.to")}>{audience(notice)}</td>
          <td data-label={t("admin.notices.where")}>{channelNames(notice.channels)}</td>
          <td data-label={t("admin.notices.by")}><PersonChip id={notice.author.id} name={notice.author.name} size={22}/></td>
          <td data-label={t("admin.notices.when")}>{when(notice.createdAt)}</td>
          <td className="ad-record-status">
            <span className={`ad-status${notice.state === "sent" ? "" : notice.state === "failed" ? " refused" : " task-running"}`}>
              {notice.state === "sent" ? t("admin.notices.state.sent", { count: notice.recipients ?? 0 }) : t(`admin.notices.state.${notice.state}`)}
            </span>
            {notice.state !== "sent" && notice.recipients !== undefined && <p className="ad-hint">{t("admin.notices.state.sent", { count: notice.recipients })}</p>}
            {notice.detail && <p className="ad-hint">{notice.detail}</p>}
          </td>
        </tr>)}</tbody>
      </table>}
    </section>
  </>;
}
