import { useEffect, useRef, useState } from "react";
import { useT } from "@open-workspace/client-core/i18n";
import { useFormatLocale } from "@open-workspace/client-core/localization";
import { displayDateFormatter } from "@open-workspace/client-core/model";
import { Button } from "@open-workspace/client-core/ui/Button";
import { Dialog } from "@open-workspace/client-core/ui/Dialog";
import { ArrowOutward, Dialpad, Pause, Play, Info, Maximize, Mic, MicOff, Minimize, Phone, PhoneOff, Volume2 } from "@open-workspace/client-core/ui/icons";
import { Select } from "@open-workspace/client-core/ui/Select";
import { Avatar } from "./common";
import { Keypad } from "./PhoneKeypad";
import { listDevices, type Devices } from "./call/devices";
import { changePhone, connectPhone, hangUp, minimizePhone, phoneDevices, selectMicrophone, selectSpeaker, toggleMute, tone, usePhone, type DirectoryExtension, type PhoneCall } from "./call/phone";
import "./mini-call.css";
import "./phone.css";

export interface Member { userId: string; name: string; picture?: string }

export function duration(ms: number) {
  const seconds = Math.max(0, Math.floor(ms / 1000));
  return [Math.floor(seconds / 60), seconds % 60].map(n => String(n).padStart(2, "0")).join(":");
}

function MicButton({ caption = false }: { caption?: boolean }) {
  const t = useT();
  const { muted } = usePhone();
  const label = caption ? t(muted ? "meet.phone.unmute" : "meet.phone.mute") : t(muted ? "meet.control.micOn" : "meet.control.micOff");
  return <button type="button" className={`mc-mini-icon${muted ? " off" : ""}`} title={label} aria-label={label} aria-pressed={!!muted} onClick={toggleMute}>
    <span>{muted ? <MicOff size={caption ? 24 : 20}/> : <Mic size={caption ? 24 : 20}/>}</span>
    {caption && label}
  </button>;
}

function EndButton({ caption = false, large = false }: { caption?: boolean; large?: boolean }) {
  const t = useT();
  const label = t("meet.phone.end");
  return <button type="button" className="mc-mini-leave" aria-label={label} title={label} onClick={() => void hangUp()}>
    <span><PhoneOff size={caption || large ? 24 : 20} filled/></span>{caption && label}
  </button>;
}

interface PartyProps { call: PhoneCall; member?: Member }

function Party({ call, member, compact, status }: PartyProps & { compact?: boolean; status: string }) {
  const t = useT();
  return <div className="mp-party">
    {!compact && (member ? <Avatar id={member.userId} name={member.name} picture={member.picture} size={96}/> :
      <div className="mp-avatar"><Phone size={48} filled/></div>)}
    <strong role={call.answered ? "timer" : "status"}>{status}</strong>
    <h2 dir="auto">{member?.name || call.number || t("meet.phone.unknown")}</h2>
    <p>{call.lineName || (member ? t("meet.phone.extension", { number: call.number }) : t("meet.phone.internal"))}</p>
  </div>;
}

export function IncomingCall({ call, member }: PartyProps) {
  const t = useT();
  const { busy } = usePhone();
  const label = t("meet.phone.incoming");
  return <section className="mp-active mp-incoming" role="alertdialog" aria-label={label}>
    <Party call={call} member={member} status={label}/>
    <div className="mp-answer-actions">
      <button type="button" disabled={busy} onClick={() => void hangUp()}>
        <span><PhoneOff size={24} filled/></span>{t("meet.ring.decline")}
      </button>
      <button type="button" disabled={busy} onClick={() => void connectPhone(call)}>
        <span><Phone size={24} filled/></span>{t("meet.phone.answer")}
      </button>
    </div>
  </section>;
}

function AudioSettings() {
  const t = useT();
  const [devices, setDevices] = useState<Devices>();
  const [selected, setSelected] = useState(phoneDevices);
  const [changing, setChanging] = useState(false);
  const [failed, setFailed] = useState(false);
  const { problem } = usePhone();
  useEffect(() => {
    const refresh = () => void listDevices().then(setDevices);
    refresh();
    navigator.mediaDevices?.addEventListener("devicechange", refresh);
    return () => navigator.mediaDevices?.removeEventListener("devicechange", refresh);
  }, []);
  const canChooseSpeaker = typeof HTMLMediaElement.prototype.setSinkId === "function" && devices?.speakers.some(d => d.deviceId && d.deviceId !== "default");
  const options = (items?: MediaDeviceInfo[]) => [
    { value: "", label: t("meet.green.systemSpeaker") },
    ...(items ?? []).filter(d => d.deviceId && d.deviceId !== "default").map((d, i) => ({
      value: d.deviceId, label: d.label || t("meet.devices.unnamed", { number: i + 1 }),
    })),
  ];
  async function change(kind: "speaker" | "microphone", value: string) {
    setChanging(true);
    try {
      if (kind === "speaker") { setFailed(false); await selectSpeaker(value); }
      else await selectMicrophone(value);
      setSelected(phoneDevices());
    } catch { setFailed(true); }
    finally { setChanging(false); }
  }
  return <div className="mp-audio">
    <Select label={t("meet.devices.speaker")} value={selected.speaker} options={options(canChooseSpeaker ? devices?.speakers : undefined)}
      error={failed ? t("meet.devices.outputFailed") : undefined} disabled={changing || !canChooseSpeaker}
      onChange={e => void change("speaker", e.target.value)}/>
    <Select label={t("meet.devices.microphone")} value={selected.microphone === "default" ? "" : selected.microphone}
      options={options(devices?.microphones)} error={problem === "mic" ? t("meet.phone.mic") : undefined} disabled={changing || !devices?.microphones.length}
      onChange={e => void change("microphone", e.target.value)}/>
  </div>;
}

function Details({ call }: { call: PhoneCall }) {
  const t = useT();
  const { number, lines } = usePhone();
  const local = call.line ? lines?.find(l => l.id === call.line)?.number : number;
  const when = displayDateFormatter(useFormatLocale(), { month: "short", day: "numeric", hour: "numeric", minute: "2-digit" });
  const other = call.number || t("meet.phone.unknown");
  const caller = call.incoming ? other : local;
  const recipient = call.incoming ? local : other;
  return <dl className="mp-details">
    <dt>{t("meet.phone.line")}</dt><dd>{call.lineName || t("meet.phone.internal")}</dd>
    {caller && <><dt>{t("meet.phone.caller")}</dt><dd>{caller}</dd></>}
    {recipient && <><dt>{t("meet.phone.recipient")}</dt><dd>{recipient}</dd></>}
    {call.codec && call.codec !== "auto" && <><dt>{t("meet.phone.encoding")}</dt><dd>{call.codec.toUpperCase()}</dd></>}
    <dt>{t("meet.phone.started")}</dt><dd>{when(call.at)}</dd>
  </dl>;
}

function canTransfer(entry: DirectoryExtension, number: string | undefined, call: PhoneCall) {
  return !entry.inactive && !(call.line && entry.internalOnly) && entry.number !== number && entry.user !== call.peer;
}

function Transfer({ members, call, close }: { members: Member[]; call: PhoneCall; close(): void }) {
  const t = useT();
  const { extensions, number, busy } = usePhone();
  const [target, setTarget] = useState("");
  const choices = (extensions ?? []).filter(e => canTransfer(e, number, call))
    .map(e => ({ value: e.user, label: [members.find(m => m.userId === e.user)?.name, e.number].filter(Boolean).join(" · ") }));
  return <div className="mp-audio">
    <p className="mp-transfer-hint">{t("meet.phone.transferHint")}</p>
    <Select label={t("meet.phone.target")} value={target} options={[{ value: "", label: t("meet.phone.choose") }, ...choices]}
      onChange={e => setTarget(e.target.value)}/>
    <Button variant="filled" icon={ArrowOutward} disabled={busy || !choices.some(option => option.value === target)} onClick={() => { close(); void changePhone("transfer", target); }}>
      {t("meet.phone.transfer")}
    </Button>
  </div>;
}

export function ActiveCall({ call, member, members }: PartyProps & { members: Member[] }) {
  const t = useT();
  const [panel, setPanel] = useState<"keys" | "audio" | "details" | "transfer" | "">("");
  const [time, setTime] = useState(Date.now);
  const { busy, extensions, number } = usePhone();
  const transferable = extensions?.some(e => canTransfer(e, number, call));
  const keys = panel === "keys" && !call.held;
  const keypad = useRef<HTMLButtonElement>(null);
  const hideKeys = () => {
    setPanel("");
    requestAnimationFrame(() => keypad.current?.focus());
  };
  useEffect(() => { const timer = setInterval(() => setTime(Date.now()), 1000); return () => clearInterval(timer); }, []);
  return <section className={`mp-active${keys ? " with-keys" : ""}`} aria-label={t("meet.phone.current")}
    onKeyDown={e => {
      if (!keys || e.altKey || e.ctrlKey || e.metaKey) return;
      if (e.key === "Escape") hideKeys();
      else if (/^[0-9*#]$/.test(e.key) && !e.repeat) tone(e.key);
      else return;
      e.preventDefault();
    }}>
    <Party call={call} member={member} compact={keys} status={call.held ? t("meet.phone.held") : call.answered ? duration(time - call.answered) : t(`meet.phone.${call.state}`)}/>
    {keys ? <>
      <Keypad press={tone} autoFocus/>
      <div className="mp-call-actions">
        <EndButton large/>
        <button type="button" className="mp-hide" onClick={hideKeys}>{t("meet.phone.hideKeys")}</button>
      </div>
    </> : <>
      {call.state === "connected" && (!call.held || call.mine) && <div className="mp-secondary">
        <button type="button" disabled={busy} aria-pressed={!!call.mine} onClick={() => void changePhone(call.mine ? "resume" : "hold")}>
          {call.mine ? <Play size={18}/> : <Pause size={18}/>}{t(call.mine ? "meet.phone.resume" : "meet.phone.hold")}
        </button>
        {transferable && <button type="button" disabled={busy} aria-haspopup="dialog" onClick={() => setPanel("transfer")}>
          <ArrowOutward size={18}/>{t("meet.phone.transfer")}
        </button>}
      </div>}
      <div className="mp-tools">
        <button type="button" aria-haspopup="dialog" onClick={() => setPanel("audio")}>
          <span><Volume2 size={24} filled/></span>{t("meet.phone.audioDevice")}
        </button>
        <button type="button" aria-haspopup="dialog" onClick={() => setPanel("details")}>
          <span><Info size={24}/></span>{t("meet.phone.details")}
        </button>
        <MicButton caption/>
        <button type="button" title={t("meet.window.minimize")} onClick={() => minimizePhone(true)}>
          <span><Minimize size={24}/></span>{t("meet.phone.minimize")}
        </button>
        <EndButton caption/>
        <button ref={keypad} type="button" disabled={!call.tones || call.held} onClick={() => setPanel("keys")}>
          <span><Dialpad size={24}/></span>{t("meet.phone.keypad")}
        </button>
      </div>
      <Dialog open={!!panel} onOpenChange={open => { if (!open) setPanel(""); }} closeLabel={t("meet.close")}
        title={t(panel === "transfer" ? "meet.phone.transfer" : panel === "details" ? "meet.phone.details" : "meet.phone.audioDevice")}>
        {panel === "transfer" ? <Transfer members={members} call={call} close={() => setPanel("")}/> : panel === "details" ? <Details call={call}/> : <AudioSettings/>}
      </Dialog>
    </>}
  </section>;
}

export function PhoneOverlay() {
  const t = useT();
  const { call, busy, problem, minimized } = usePhone();
  const [page, setPage] = useState(location.hash);
  useEffect(() => {
    const changed = () => setPage(location.hash);
    window.addEventListener("hashchange", changed);
    return () => window.removeEventListener("hashchange", changed);
  }, []);
  const ringing = call?.incoming && call.state === "ringing";
  useEffect(() => {
    if (!ringing) return;
    navigator.vibrate?.([400, 200, 400]);
    if (!window.AudioContext) return;
    const audio = new AudioContext();
    const chime = () => {
      if (audio.state !== "running") return;
      for (const [pitch, delay] of [[523, 0], [659, 0.2]]) {
        const start = audio.currentTime + delay;
        const oscillator = audio.createOscillator();
        oscillator.frequency.value = pitch;
        const gain = audio.createGain();
        gain.gain.setValueAtTime(0, start);
        gain.gain.linearRampToValueAtTime(0.07, start + 0.02);
        gain.gain.linearRampToValueAtTime(0, start + 0.36);
        oscillator.connect(gain).connect(audio.destination);
        oscillator.start(start);
        oscillator.stop(start + 0.37);
      }
    };
    void audio.resume().then(chime, () => undefined);
    const timer = setInterval(chime, 3500);
    return () => { clearInterval(timer); void audio.close(); };
  }, [ringing]);
  if (!call || call.other || (!minimized && page.startsWith("#/meet/calls"))) return null;
  if (ringing) return <div className="meet-incoming" role="alertdialog" aria-label={t("meet.phone.incoming")}>
    <div className="mp-avatar"><Phone size={24}/></div>
    <div><h2>{call.number || t("meet.phone.unknown")}</h2><p>{t("meet.phone.incoming")} · {call.lineName || t("meet.phone.internal")}</p></div>
    {problem && <p role="alert">{t(`meet.phone.${problem}`)}</p>}
    <div className="meet-incoming-actions">
      <Button variant="outlined" icon={PhoneOff} disabled={busy} onClick={() => void hangUp()}>{t("meet.ring.decline")}</Button>
      <Button icon={Phone} disabled={busy} onClick={() => void connectPhone(call)}>{t("meet.phone.answer")}</Button>
    </div>
  </div>;
  return <section className="mc-mini mp-dock" aria-label={t("meet.phone.current")}>
    <span className="mc-mini-dot"/><span className="mc-mini-title">{call.number || t("meet.phone.unknown")}</span>
    <div className="mc-mini-controls">
      <MicButton/>
      <a className="mc-mini-back" href="#/meet/calls" onClick={() => minimizePhone(false)} aria-label={t("meet.phone.return")}><Maximize size={20}/><span className="mc-mini-back-label">{t("meet.phone.return")}</span></a>
      <EndButton/>
    </div>
  </section>;
}
