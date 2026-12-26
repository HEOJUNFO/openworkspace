import { workspaceOrigin } from "@open-workspace/client-core/server";
import { displayDateFormatter } from "@open-workspace/client-core/model";
import { lazy, Suspense, useCallback, useEffect, useId, useLayoutEffect, useMemo, useRef, useState, useSyncExternalStore, type FormEvent } from "react";
import { useMeetingScheduler } from "@open-workspace/client-core/meeting-scheduler";
import type { AppPageProps } from "@open-workspace/client-core/apps";
import { sessionScope, useSession } from "@open-workspace/client-core/account";
import { PageSurface } from "@open-workspace/client-core/frames/PageSurface";
import { LazyHairlineStage } from "@open-workspace/client-core/atmosphere";
import { callCapability } from "@open-workspace/client-core/capabilities";
import { inCall as browserInCall } from "@open-workspace/client-core/capture/call-presence";
import type { Floating } from "@open-workspace/client-core/floating";
import { useFormFactor } from "@open-workspace/client-core/form-factor";
import { keep, KeptPlace } from "@open-workspace/client-core/kept";
import { useT } from "@open-workspace/client-core/i18n";
import { useSidebarHeaderAction } from "@open-workspace/client-core/interface";
import { useLiveEvents } from "@open-workspace/client-core/live";
import { useFormatLocale, deviceTimeZone, useLocalizationPreferences } from "@open-workspace/client-core/localization";
import { PersonChip } from "@open-workspace/client-core/people/PersonCard";
import { errorText } from "@open-workspace/client-core/shell";
import { LoadingBar } from "@open-workspace/client-core/ui/LoadingBar";
import { refreshPhone, takeContactNumber, usePhone } from "./call/phone";
import { PhoneHistory, PhonePanel, usePhoneHistory } from "./Phone";
import { Dialpad, CalendarDays, Check, ChevronLeft, ChevronRight, Copy, Keyboard, Link, Phone, PhoneOff, Plus, Search, Users, Video, VideoCall, X } from "@open-workspace/client-core/ui/icons";
import { meetingCodeOf } from "@open-workspace/core/meeting-code";
import type { CallView } from "@open-workspace/core/call";
import type { AttendeeNotesView } from "@open-workspace/core/call-agent";
import { addDays } from "@open-workspace/intl/time";
import { CALL_ORIGIN, CALLS_SERVICE, MEET_EVENTS, type MeetingView } from "./common";
import { parseTranscriptSegmentRoute } from "./knowledge-navigation";
import { dateText, dayIn, dayNumber, meetingDay, meetingTime, todayIn, weekOf } from "./when";
import { GuestLinkControls } from "./GuestLinkControls";
import { AttendanceReports } from "./Attendance";
import { CALL_SLOT, keptCall, roomKey } from "./call/kept";
import "./meet.css";

/*
 * Meet in the page (R2; RTC-057, RTC-058), following Google Meet: the home page with its rail of Meetings and Calls, a
 * field for a code and New meeting; the green room before joining; the call with its tiles, its bar of controls and
 * its side panels (Room.tsx). Calls ring here while the page is open (RTC-058). Every action calls a capability, and
 * the server decides who may do what whatever this page shows.
 */

const Room = lazy(() => import("./Room"));
const TranscriptSource = lazy(() => import("./RecordingFile").then(module => ({ default: module.TranscriptSource })));
const MinutesSource = lazy(() => import("./RecordingFile").then(module => ({ default: module.MinutesSource })));

/** The parts of the address after `#/meet`. */
const partsOf = (route: string) => route.replace(/^\/+/, "").split("/").slice(1).filter(Boolean);
export const go = (path: string) => { location.hash = `#/meet${path ? `/${path}` : ""}`; };

export default function Meet(props: AppPageProps) {
  const session = sessionScope(useSession());
  const phone = useFormFactor() === "mobile";
  // `?answer=1` follows the call's id when the person accepted it from the ringing card.
  const [first, second, third, revision, evidence] = partsOf(props.route.split("?")[0]);
  const code = first ? meetingCodeOf(first) : undefined;
  const transcriptTarget = useMemo(() => parseTranscriptSegmentRoute(props.route), [props.route]);
  let page;
  if (first === "minutes" && second && third && /^\d+$/.test(third)) page = <MinutesSource key={[second, third, revision, evidence].join("/")} summary={second} item={Number(third)} revision={revision === undefined ? undefined : Number(revision)} evidence={evidence === undefined ? undefined : Number(evidence)}/>;
  else if (transcriptTarget) {
    page = <TranscriptSource key={props.route} target={transcriptTarget}/>;
  }
  else if (first === "call" && second) page = <KeptRoom key={second} kind="call" id={second} answer={new URLSearchParams(location.hash.split("?")[1] ?? "").get("answer") === "1"} phone={phone}/>;
  else if (code && first !== "calls") page = <KeptRoom key={code} kind="meeting" id={code} phone={phone}/>;
  else page = <Home key={session} tab={first === "calls" ? "calls" : "meetings"} phone={phone} app={props.app}/>;
  return <div className={`meet ${phone ? "meet-phone" : ""}`}>
    <Suspense fallback={<div className="meet-loading"><LoadingBar/></div>}>{page}</Suspense>
  </div>;
}

/**
 * A meeting's room, held by the shell above the routes so that the call goes on while the person opens a Doc or
 * another app in the same tab, and shown here while its page is open (RTC-063, CAP-003). A tab is in one call at a
 * time: the page of another meeting offers to go back to the call or to leave it, and does not replace it.
 */
export function KeptRoom({ kind, id, answer, phone, dismiss, takeFloating }: { kind: "meeting" | "call"; id: string; answer?: boolean; phone: boolean; dismiss?(): void; takeFloating?(): Floating | undefined }) {
  const t = useT();
  const key = roomKey(kind, id);
  const inCall = useSyncExternalStore(keptCall.subscribe, keptCall.get, keptCall.get);
  const other = inCall && inCall.key !== key ? inCall : undefined;
  const [otherTab] = useState(() => Boolean(dismiss && !inCall && browserInCall()));
  const [problem, setProblem] = useState<string>();
  useLayoutEffect(() => {
    if (other || otherTab) takeFloating?.()?.close();
    else keep(CALL_SLOT, key, <Room kind={kind} id={id} answer={answer} phone={phone} keptKey={key} dismiss={dismiss} takeFloating={takeFloating}/>);
  }, [other, otherTab, key, kind, id, answer, phone, dismiss, takeFloating]);
  if (otherTab) return <div className="me" role="status">
    <p>{t("meet.green.elsewhere")}</p>
    <button type="button" className="me-home" onClick={dismiss}>{t("meet.close")}</button>
  </div>;
  if (other) return <div className="me" role="region" aria-label={t("meet.elsewhere.title")}>
    <h1>{t("meet.elsewhere.title")}</h1>
    <p>{t("meet.elsewhere.text")}</p>
    {problem && <p role="alert">{problem}</p>}
    <div className="me-actions">
      {dismiss && <button type="button" className="me-again" onClick={dismiss}>{t("meet.close")}</button>}
      <a className="me-home" href={other.href}>{t("meet.mini.back")}</a>
      <button type="button" className="me-again" onClick={() => { setProblem(undefined); void other.leave().catch((error: unknown) => setProblem(errorText(error))); }}>{t("meet.elsewhere.leave")}</button>
    </div>
  </div>;
  return <KeptPlace slot={CALL_SLOT}/>;
}

function Home({ tab, phone, app }: { tab: "meetings" | "calls"; phone: boolean; app: AppPageProps["app"] }) {
  const t = useT();
  const wideSidebar = useSidebarHeaderAction();
  const locale = useFormatLocale();
  const scheduler = useMeetingScheduler();
  const zone = useLocalizationPreferences()?.context.timeZone ?? deviceTimeZone();
  const [day, setDay] = useState(() => todayIn(zone));
  const schedule = scheduler.open && (() => scheduler.open?.({ date: day, onScheduled: setDay }));
  const [code, setCode] = useState("");
  const [problem, setProblem] = useState<string>();
  // Where the organization turned calls off, meetings are still planned and nothing that holds one is offered (RAT-01).
  const off = Boolean(useSession()?.servicesOff?.includes(CALLS_SERVICE));
  const valid = meetingCodeOf(code);
  const join = (event: FormEvent) => {
    event.preventDefault();
    if (valid) go(valid);
    else setProblem(t("meet.home.badCode"));
  };
  return <PageSurface
    mode="workspace"
    app={app}
    title={t("meet.home.product")}
    className="mh"
    barNavigation={tab !== "calls" ? <div className="mh-bar-center">
      <form className="mh-code" onSubmit={join}>
        <label className="mh-code-field">
          <Keyboard size={20}/>
          <input value={code} onChange={(event) => { setCode(event.target.value); setProblem(undefined); }} placeholder={t("meet.home.codePlaceholder")} aria-label={t("meet.home.codePlaceholder")}/>
        </label>
        <button type="submit" className="mh-join" disabled={off || !code.trim()} title={off ? t("meet.home.callsOff") : undefined}>{t("meet.home.join")}</button>
      </form>
      <NewMeeting off={off} schedule={schedule}/>
    </div> : undefined}
    sidebar={(
      <nav className={wideSidebar ? "mh-rail mh-rail-list" : "mh-rail"} aria-label={t("meet.home.rail")}>
        <a href="#/meet" className={tab === "meetings" ? "current" : ""} aria-current={tab === "meetings" ? "page" : undefined}>
          <span className="mh-rail-pill" aria-hidden="true"><Video size={20} filled={tab === "meetings"}/></span>
          <span>{t("meet.home.meetings")}</span>
        </a>
        <a href="#/meet/calls" className={tab === "calls" ? "current" : ""} aria-current={tab === "calls" ? "page" : undefined}>
          <span className="mh-rail-pill" aria-hidden="true"><Phone size={20}/></span>
          <span>{t("meet.home.calls")}</span>
        </a>
      </nav>
    )}
    chrome={{
      barClassName: `mh-bar ${tab === "calls" ? "mh-bar-calls" : ""}`,
      barEndClassName: "mh-bar-end",
      logoClassName: "mh-logo",
      logoHref: "#/meet",
      logoText: t("meet.home.product"),
      appPanels: "none",
      bodyClassName: "mh-body",
    }}
  >
    <main className="mh-main">
      {off && <p className="mh-problem" role="status">{t("meet.home.callsOff")}</p>}
      {problem && <p className="mh-problem" role="alert">{problem}</p>}
      {tab === "calls" ? <Calls off={off}/> : <Meetings locale={locale} phone={phone} off={off} day={day} setDay={setDay} schedule={schedule}/>}
      {scheduler.view}
    </main>
  </PageSurface>;
}

/** New meeting: for later, now, or scheduled in Calendar. */
function NewMeeting({ compact = false, off = false, schedule }: { compact?: boolean; off?: boolean; schedule?: () => void }) {
  const title = useId();
  const t = useT();
  const [open, setOpen] = useState(false);
  const [link, setLink] = useState<MeetingView>();
  const [copied, setCopied] = useState(false);
  const [problem, setProblem] = useState<string>();
  const holder = useRef<HTMLDivElement>(null);
  const trigger = useRef<HTMLButtonElement>(null);
  useEffect(() => {
    if (!open) return;
    const close = (event: MouseEvent) => { if (!holder.current?.contains(event.target as Node)) setOpen(false); };
    document.addEventListener("mousedown", close);
    return () => document.removeEventListener("mousedown", close);
  }, [open]);
  useEffect(() => {
    if (!copied) return;
    const timer = window.setTimeout(() => setCopied(false), 2000);
    return () => window.clearTimeout(timer);
  }, [copied]);
  const later = async () => {
    setOpen(false);
    setCopied(false);
    try { setLink((await callCapability<{ meeting: MeetingView }>("meet.meeting.create", {})).meeting); } catch (error) { setProblem(errorText(error)); }
  };
  const now = async () => {
    setOpen(false);
    try { go((await callCapability<{ meeting: MeetingView }>("meet.session.create", {})).meeting.code); } catch (error) { setProblem(errorText(error)); }
  };
  const copyLink = () => {
    if (!link) return;
    const url = `${workspaceOrigin()}/#/meet/${link.code}`;
    void navigator.clipboard?.writeText(url);
    setCopied(true);
  };
  const joinUrl = link ? `${workspaceOrigin()}/#/meet/${link.code}` : "";
  return <div className="mh-new" ref={holder} onKeyDown={(event) => {
    if (event.key === "Escape" && (open || link)) {
      setOpen(false); setLink(undefined); trigger.current?.focus();
    }
  }}>
    <button type="button" ref={trigger} className={`mh-pill mh-pill-new ${compact ? "mh-pill-large" : ""}`} aria-haspopup="menu" aria-expanded={open} onClick={() => setOpen(!open)}>{!compact && <VideoCall size={20}/>}<span>{compact ? t("meet.home.new") : t("meet.home.newMeeting")}</span></button>
    {open && <div className="mh-menu" role="menu">
      <button type="button" role="menuitem" onClick={later}><Link size={20}/><span>{t("meet.home.forLater")}</span></button>
      <button type="button" role="menuitem" onClick={now} disabled={off} title={off ? t("meet.home.callsOff") : undefined}><Plus size={20}/><span>{t("meet.home.instant")}</span></button>
      <button type="button" role="menuitem" onClick={() => { setOpen(false); schedule?.(); }} disabled={!schedule} title={!schedule ? t("meet.home.scheduleWhy") : undefined}><CalendarDays size={20}/><span>{t("meet.home.schedule")}</span></button>
    </div>}
    {link && <div className="mh-dialog-backdrop" onClick={() => setLink(undefined)}>
      <div className="mh-dialog" role="dialog" aria-modal="true" aria-labelledby={title} onClick={(event) => event.stopPropagation()}>
        <div className="mh-dialog-head">
          <h2 id={title}>{t("meet.home.linkTitle")}</h2>
          <button type="button" className="mh-dialog-close" aria-label={t("meet.close")} title={t("meet.close")} onClick={() => setLink(undefined)}><X size={20}/></button>
        </div>
        <p className="mh-dialog-intro">{t("meet.home.linkText")}</p>
        <div className="mh-link-card">
          <div className="mh-link">
            <span data-testid="meeting-link">{joinUrl}</span>
            <button type="button" className="mh-link-copy" aria-label={copied ? t("meet.home.copied") : t("meet.home.copy")} title={copied ? t("meet.home.copied") : t("meet.home.copy")} onClick={copyLink}>{copied ? <Check size={20}/> : <Copy size={20}/>}</button>
          </div>
        </div>
        <GuestLinkControls key={link.id} meeting={link}/>
        <div className="mh-dialog-actions">
          <button type="button" className="mh-primary" onClick={() => go(link.code)} disabled={off} title={off ? t("meet.home.callsOff") : undefined}>{t("meet.home.joinNow")}</button>
        </div>
      </div>
    </div>}
    {problem && <p className="mh-problem" role="alert">{problem}</p>}
  </div>;
}

/** Interactive 3D Hairline studio stage illustration for an open day in Meetings. */
function EmptyIllustration() {
  return <div className="mh-illustration" aria-hidden="true">
    <LazyHairlineStage variant="meet-empty" frameless alive interactive/>
  </div>;
}

/** When a meeting starts on the reader's clock, with the meeting's own time and zone beside it where they read differently (G7). */
function MeetingTime({ meeting, zone, locale }: { meeting: MeetingView; zone: string; locale: string }) {
  const t = useT();
  const when = meetingTime(meeting, zone, locale);
  if (!when) return <div className="mh-list-time">{meeting.call ? t("meet.home.now") : t("meet.home.anytime")}</div>;
  return <div className="mh-list-time">
    {when.time}
    {when.own && <small className="mh-list-zone" title={t("meet.home.ownZone", { zone: meeting.timeZone })}>{when.own}</small>}
  </div>;
}

function Meetings({ locale, phone, off, day, setDay, schedule }: {
  locale: string; phone: boolean; off: boolean; day: string; setDay(day: string): void; schedule?: () => void;
}) {
  const t = useT();
  // The reader's own zone, as their settings resolved it (G7): their days and their clock, never the browser's unless they follow it.
  const zone = useLocalizationPreferences()?.context.timeZone ?? deviceTimeZone();
  const [meetings, setMeetings] = useState<MeetingView[]>();
  const [attendeeNotes, setAttendeeNotes] = useState<AttendeeNotesView[]>([]);
  const [problem, setProblem] = useState<string>();
  const today = todayIn(zone);
  const read = useCallback(() => { void callCapability<{ meetings: MeetingView[] }>("meet.meeting.list", {}).then((answer) => { setMeetings(answer.meetings); setProblem(undefined); }, (error) => { setMeetings(undefined); setProblem(errorText(error)); }); }, []);
  const readNotes = useCallback(() => { void callCapability<{ notes: AttendeeNotesView[] }>("meet.attendee.notes.list", { limit: 10 }).then((answer) => setAttendeeNotes(answer.notes), () => undefined); }, []);
  useEffect(read, [read]);
  useEffect(readNotes, [readNotes]);
  useLiveEvents([MEET_EVENTS.meetings, "rtc.call.*"], read, read);
  useLiveEvents([MEET_EVENTS.attendeeNotesReady], readNotes, readNotes);
  const week = useMemo(() => weekOf(day), [day]);
  const shift = (days: number) => setDay(addDays(day, days));
  const onDay = (meetings ?? []).filter((meeting) => {
    const held = meetingDay(meeting, zone);
    return held ? held === day : day === today && Boolean(meeting.call || dayIn(meeting.createdAt, zone) === today);
  });
  return <section className="mh-day" aria-label={t("meet.home.meetings")}>
    <div className="mh-day-head">
      <div className="mh-day-title">
        <h1>{dateText(day, locale, { weekday: "short", month: "short", day: "numeric" })}</h1>
        <a className="mh-calendar-link" href="#/calendar" aria-label={t("meet.home.openCalendar")} title={t("meet.home.openCalendar")}><CalendarDays size={20}/></a>
      </div>
      <div className="mh-week">
        <button type="button" className="mh-arrow" aria-label={t("meet.home.previousWeek")} title={t("meet.home.previousWeek")} onClick={() => shift(-7)}><ChevronLeft size={20}/></button>
        {!phone && week.map((date) => <button key={date} type="button" className={`mh-date ${date === today ? "today" : ""} ${date === day ? "chosen" : ""}`} onClick={() => setDay(date)} aria-pressed={date === day}>
          <span>{dateText(date, locale, { weekday: "short" })}</span><strong>{dayNumber(date)}</strong>
        </button>)}
        <button type="button" className="mh-arrow" aria-label={t("meet.home.nextWeek")} title={t("meet.home.nextWeek")} onClick={() => shift(7)}><ChevronRight size={20}/></button>
      </div>
    </div>
    {problem && <p className="mh-problem" role="alert">{problem}</p>}
    {!meetings && !problem && <LoadingBar placement="list"/>}
    {meetings && !onDay.length && <div className="mh-empty">
      <EmptyIllustration/>
      <h2>{t("meet.home.nothingToday")}</h2>
      <p>{t("meet.home.nothingTodayText")}</p>
      <NewMeeting compact off={off} schedule={schedule}/>
    </div>}
    {onDay.length > 0 && <ul className="mh-list">
      {onDay.map((meeting) => <li key={meeting.id}>
        <MeetingTime meeting={meeting} zone={zone} locale={locale}/>
        <div className="mh-list-what"><strong>{meeting.title || t("meet.home.untitled")}</strong><span>{meeting.code}{meeting.call ? ` · ${t("meet.home.inProgress")}` : ""}</span></div>
        {meeting.calendarEventId && meeting.startAt && <a className="mh-pill" href={`#/calendar/day/${dayIn(Date.parse(meeting.occurrence?.start ?? meeting.startAt), zone)}?${new URLSearchParams({ event: meeting.calendarEventId, ...(meeting.recurrence && meeting.occurrence ? { start: meeting.occurrence.start } : {}) })}`}>{t(meeting.you === "host" ? "meet.home.manageSchedule" : "meet.home.viewInvitation")}</a>}
        {meeting.you === "host" && <AttendanceReports meeting={meeting.id}/>}
        <button type="button" className="mh-pill mh-pill-join" onClick={() => go(meeting.code)} disabled={off} title={off ? t("meet.home.callsOff") : undefined}>{t("meet.home.join")}</button>
      </li>)}
    </ul>}
    {attendeeNotes.length > 0 && <section className="mh-attend-notes" data-testid="attendee-notes-section" aria-label={t("meet.attend.notesHeading")}>
      <div className="mh-attend-notes-head">
        <h2>{t("meet.attend.notesHeading")}</h2>
        <span className="mh-attend-privacy">{t("meet.attend.notesPrivacy")}</span>
      </div>
      <ul className="mh-attend-notes-list">
        {attendeeNotes.map((note) => <li key={note.id} className="mh-attend-note-card" data-testid="attendee-note-card">
          <div className="mh-attend-note-top">
            <strong>{note.meetingTitle || t("meet.home.untitled")}</strong>
            <span className="mh-attend-note-meta">{t("meet.attend.notesAgent", { agent: note.agentName })}</span>
          </div>
          <div className="mh-attend-note-badges">
            {note.spokeUpdate && <span className="mh-attend-badge">{t("meet.attend.notesSpoke")}</span>}
            {note.leftReason === "person_joined" && <span className="mh-attend-badge">{t("meet.attend.notesPersonJoined")}</span>}
          </div>
          <p className="mh-attend-note-summary">{note.summary}</p>
          {note.items.length > 0 && <ul className="mh-attend-note-items">
            {note.items.map((item) => <li key={item.id}>
              <span className="mh-attend-item-kind">{t(`meet.attend.notesKind.${item.kind}`)}</span>
              {item.speaker && <strong>{item.speaker}:</strong>}
              <span>{item.text}</span>
            </li>)}
          </ul>}
        </li>)}
      </ul>
    </section>}
  </section>;
}

interface Member { userId: string; name: string; email?: string; picture?: string; role: string; state: string }

/** Interactive 3D Hairline dual-node acoustic bridge illustration for Calls empty state. */
function CallsIllustration() {
  return <div className="mh-calls-illustration" aria-hidden="true">
    <LazyHairlineStage variant="calls-empty" frameless alive interactive/>
  </div>;
}

// Leave the checkboxes free while the caller inspects a colleague.
function positionCallerCard(trigger: HTMLElement, card: { width: number; top: number; height: number }) {
  const list = trigger.closest(".mh-calls")?.getBoundingClientRect();
  const checkbox = trigger.closest("label")?.querySelector("input")?.getBoundingClientRect();
  if (!list || !checkbox) return;
  const rtl = getComputedStyle(trigger).direction === "rtl";
  const edge = 8, gap = 4;
  const left = list.left - gap - card.width;
  const right = list.right + gap;
  const fitsRight = right + card.width <= window.innerWidth - edge;
  const fitsLeft = left >= edge;
  const avatar = trigger.getBoundingClientRect();
  const top = Math.max(edge, Math.min(avatar.top, window.innerHeight - edge - card.height));
  if (fitsLeft || fitsRight) {
    return { top, left: fitsLeft && (!rtl || !fitsRight) ? left : right, width: card.width };
  }
  const space = rtl ? avatar.left : window.innerWidth - avatar.right;
  if (space >= card.width + gap + edge) {
    return { top, left: rtl ? avatar.left - gap - card.width : avatar.right + gap, width: card.width };
  }
  const available = rtl ? checkbox.left : window.innerWidth - checkbox.right;
  const width = Math.min(card.width, available - edge - gap);
  return { top: card.top, left: rtl ? edge : window.innerWidth - edge - width, width };
}

/** Calls: ring people of the organization directly, as Google Meet's Calls does, and the calls one had. */
function Calls({ off }: { off: boolean }) {
  const t = useT();
  const locale = useFormatLocale();
  const session = useSession();
  const me = session?.principal?.user.id;
  const [query, setQuery] = useState("");
  const scope = sessionScope(session);
  const [members, setMembers] = useState<Member[]>([]);
  const phone = usePhone();
  const phoneHistory = usePhoneHistory();
  // A newly assigned extension may still be waiting for the idle phone poll.
  useEffect(() => { void refreshPhone(); }, [scope]);
  const [pad, setPad] = useState(false);
  const keypadToggle = useRef<HTMLButtonElement>(null);
  const focusedPhone = phone.enabled && (pad || !!phone.call);
  const closePad = () => {
    setPad(false);
    requestAnimationFrame(() => keypadToggle.current?.focus());
  };
  const [line, setLine] = useState("");
  useEffect(() => {
    const contact = scope && takeContactNumber(scope);
    if (contact) { setQuery(contact.number); setLine(contact.line ?? ""); }
  }, [scope]);
  const searchInput = useRef<HTMLInputElement>(null);
  const recipients = useRef<HTMLUListElement>(null);
  const [chosen, setChosen] = useState<string[]>([]);
  useLayoutEffect(() => {
    if (recipients.current) recipients.current.scrollTop = recipients.current.scrollHeight;
  }, [chosen]);
  const search = t(phone.enabled && !chosen.length ? "meet.phone.search" : "meet.calls.search");
  const dialing = phone.enabled && !chosen.length && /^[+0-9 .()-]+$/.test(query.trim());
  const [history, setHistory] = useState<CallView[]>([]);
  const [problem, setProblem] = useState<string>();
  useEffect(() => {
    // A directory response requested before sign-in could otherwise put the caller back in the list.
    if (!me) return;
    let current = true;
    void callCapability<Member[]>("organization.member.list", {}).then(list => {
      if (current) setMembers(list.filter(member => member.state === "active" && member.userId !== me));
    }, () => { if (current) setMembers([]); });
    return () => { current = false; };
  }, [me]);
  const read = useCallback(() => { void callCapability<{ calls: CallView[] }>("rtc.call.list", { limit: 20 }).then((answer) => setHistory(answer.calls.filter((call) => call.origin.type === CALL_ORIGIN)), () => undefined); }, []);
  useEffect(read, [read]);
  useLiveEvents(["rtc.call.*"], read, read);
  const shown = members.filter((member) => !query.trim() || `${member.name} ${member.email ?? ""}`.toLowerCase().includes(query.trim().toLowerCase()));
  const byId = useMemo(() => new Map(members.map(member => [member.userId, member])), [members]);
  const name = (id: string) => byId.get(id)?.name ?? id;
  const extensions = useMemo(() => new Map(phone.extensions?.map(entry => [entry.user, entry])), [phone.extensions]);
  function remove(id?: string) {
    setChosen(current => id ? current.filter(user => user !== id) : []);
    searchInput.current?.focus({ preventScroll: true });
  }
  const ring = async () => {
    try { go(`call/${(await callCapability<{ call: CallView }>("meet.call.start", { users: chosen })).call.id}`); } catch (error) { setProblem(errorText(error)); }
  };
  const when = displayDateFormatter(locale, { month: "short", day: "numeric", hour: "numeric", minute: "2-digit" });
  const mixed = [...history.map(call => ({ at: call.createdAt, call })), ...phoneHistory.map(row => ({ at: row.at, row }))].sort((a, b) => b.at - a.at);
  const showHero = !phone.enabled && !query.trim() && shown.length === 0 && history.length === 0;
  return <section className="mh-calls" aria-label={t("meet.home.calls")}>
    {!phone.minimized && <div className={focusedPhone ? "mp-surface" : "mh-calls-card"}>
      {!focusedPhone && <div className="mh-calls-search">
        <label className="mh-calls-input"><Search size={24}/><input ref={searchInput} value={query} onChange={(event) => { setLine(""); setQuery(event.target.value); }} placeholder={search} aria-label={search}/></label>
        {phone.enabled && !chosen.length && <button type="button" ref={keypadToggle} className="mp-toggle mp-phone-icon" aria-label={t("meet.phone.keypad")} title={t("meet.phone.keypad")} onClick={() => { if (!dialing) setQuery(""); setPad(true); }}><Dialpad size={24}/></button>}
        {!!chosen.length && <>
          <ul className="mh-recipients" ref={recipients}>
            {chosen.map(id => {
              const person = byId.get(id);
              const label = t("workspace.recipients.remove", { name: name(id) });
              return <li key={id}>
                <PersonChip id={id} name={name(id)} picture={person?.picture} email={person?.email} size={20} defer/>
                <button type="button" aria-label={label} title={label} onClick={() => remove(id)}><X size={16}/></button>
              </li>;
            })}
          </ul>
          <button type="button" className="mh-clear" onClick={() => remove()}>{t("meet.phone.clear")}</button>
        </>}
        {(!phone.enabled || chosen.length > 0) && <button type="button" className="mh-pill mh-pill-new" disabled={off || !chosen.length} title={off ? t("meet.home.callsOff") : undefined} onClick={ring}><Phone size={20}/><span>{chosen.length > 1 ? t("meet.calls.callGroup", { count: chosen.length }) : t("meet.calls.call")}</span></button>}
      </div>}
      {phone.enabled && <PhonePanel failure={phoneHistory.find(row => row.id === phone.lastCall && row.result === "failed")}
        query={query} setQuery={setQuery} members={members} selected={!!chosen.length} pad={pad} closePad={closePad} line={line} setLine={setLine}/>}
    </div>}
    {problem && <p className="mh-problem" role="alert">{problem}</p>}
    {showHero ? <div className="mh-calls-hero">
      <CallsIllustration/>
      <h2>{t("meet.calls.heroTitle")}</h2>
      <p>{t("meet.calls.heroSubtitle")}</p>
    </div> : <>
      {!focusedPhone && !dialing && shown.length > 0 && <div className="mh-calls-section">
        <h2 className="mh-calls-heading"><Users size={18}/>{t("meet.calls.people")}</h2>
        <ul className="mh-people">
          {shown.map(member => {
            const id = member.userId;
            const extension = extensions.get(id);
            const number = extension?.number;
            const reason = extension?.inactive ? t("meet.phone.inactiveReason") : undefined;
            const selected = chosen.includes(id);
            return <li key={id} data-selected={selected}>
              <label>
                <input type="checkbox" checked={selected} onChange={() => setChosen(selected ? chosen.filter(user => user !== id) : [...chosen, id])}
                  aria-label={t("meet.calls.choose", { name: member.name })}/>
                <PersonChip id={id} name={member.name} picture={member.picture} size={40} avatarOnly defer positionCard={positionCallerCard}/>
                <span className="mh-identity"><strong dir="auto">{member.name}</strong>{member.email && <small dir="auto">{member.email}</small>}</span>
              </label>
              {number && <button type="button" disabled={!!chosen.length || extension?.inactive} className="mh-extension" data-inactive={extension?.inactive}
                aria-label={t("meet.phone.extension", { number })} aria-description={reason} title={reason ?? t("meet.phone.extension", { number })}
                onClick={() => { setLine(""); setQuery(number); setPad(true); }}>
                {extension?.inactive ? <PhoneOff size={16}/> : <Phone size={16}/>}<bdi dir="ltr">{number}</bdi>
              </button>}
            </li>;
          })}
        </ul>
      </div>}
      {(!focusedPhone || phone.minimized) && <div className="mh-calls-section">
        <h2 className="mh-calls-heading">{t("meet.calls.history")}</h2>
        {!mixed.length && <p className="mh-quiet">{t("meet.calls.noHistory")}</p>}
        <ul className="mh-history">
          {mixed.map(entry => {
            if ("row" in entry) return <PhoneHistory key={entry.row.id} row={entry.row} when={when(entry.row.at)} dial={() => { setQuery(entry.row.number); setLine(entry.row.line ?? ""); }}/>;
            const call = entry.call;
            return <li key={call.id}>
            <span className="mh-history-icon" aria-hidden="true"><Phone size={18}/></span>
            <span><strong>{call.createdBy === me ? t("meet.calls.outgoing") : t("meet.calls.incoming", { name: name(call.createdBy) })}</strong>
              <small>{when(call.createdAt)} · {t(`meet.calls.state.${call.state === "ended" || call.state === "failed" ? "ended" : "live"}`)}</small></span>
            {!phone.call && call.state !== "ended" && call.state !== "failed" && <button type="button" className="mh-pill mh-pill-join" disabled={off} title={off ? t("meet.home.callsOff") : undefined} onClick={() => go(`call/${call.id}`)}>{t("meet.home.join")}</button>}
          </li>; })}
        </ul>
      </div>}
    </>}
  </section>;
}
