import { LoadingBar } from "@open-workspace/client-core/ui/LoadingBar";
import { displayFormats, displayNumber } from "@open-workspace/client-core/localization";
import { displayDate } from "@open-workspace/client-core/model";
import { useCallback, useEffect, useState } from "react";
import { callCapability as capability } from "@open-workspace/client-core/capabilities";
import { useLocale, useT } from "@open-workspace/client-core/i18n";
import { errorText } from "@open-workspace/client-core/shell";
import { restoreActions, restoreSkips, type JournalCheck, type JournalProblem, type RestoreReport, type RestoreStep } from "@open-workspace/core/operations";

/*
 * Reporting › Backup and restore (EN3; ENT-042, ENT-043, ENT-044), for the deployment's administrators. Backing up and
 * restoring are commands on the server's machine (`ows backup`, `ows restore`); the page shows
 * what the last restore did and whether the server is still held, with the release, and reads the journal of
 * revocations back. It follows the Admin console's layout already recorded (docs/ui/admin.md, "Operations"); Google's
 * console has no page for restoring a deployment of one's own, so there is nothing of Google's to measure it against.
 */

function useWhen() {
  const locale = useLocale();
  return (time: number) => displayDate(time, locale, { dateStyle: "medium", timeStyle: "medium" });
}

function Problems({ problems }: { problems: JournalProblem[] }) {
  const t = useT();
  function describe(problem: JournalProblem) {
    const { kind, from, to, seq } = problem;
    if (kind === "unreadable") return t("admin.restore.problem.unreadable");
    if (kind === "gap" && from !== undefined && to !== undefined) {
      return from === to
        ? t("admin.restore.problem.missing", { seq: from })
        : t("admin.restore.problem.gap", { from, to });
    }
    if (kind === "signature" && seq !== undefined) return t("admin.restore.problem.signature", { seq });
    if (kind === "chain" && seq !== undefined) return t("admin.restore.problem.chain", { seq, previous: seq - 1 });
    return problem.message;
  }
  return <ul className="ad-error" aria-label={t("admin.restore.problems")}>
    {problems.map((problem, index) => <li key={index}>{describe(problem)}</li>)}
  </ul>;
}

function stepSummary(step: RestoreStep, t: ReturnType<typeof useT>) {
  // Reports saved before the structured fields were added retain their original text.
  if (!step.action || !restoreActions.includes(step.action)) return step.summary;
  const params = step.parameters ?? {};
  if (step.action === "access" && !params.subject) {
    return t("admin.restore.action.access", { ...params, subject: t("admin.notices.kind.organization") });
  }
  if (step.action === "delegation" && !params.place) {
    return t("admin.restore.action.delegation", { ...params, place: t("admin.operations.unknown") });
  }
  if (step.action === "event" && !params.subject) {
    return t("admin.restore.action.event", { subject: t("admin.operations.unknown") });
  }
  return t(`admin.restore.action.${step.action}`, params);
}

function Steps({ steps, label, reasons }: { steps: RestoreStep[]; label: string; reasons?: boolean }) {
  const t = useT();
  const when = useWhen();
  return <table className="ad-table" aria-label={label}>
    <thead><tr><th>{t("admin.restore.seq")}</th><th>{t("admin.restore.when")}</th><th>{t("admin.restore.what")}</th>{reasons && <th>{t("admin.restore.why")}</th>}</tr></thead>
    <tbody>{steps.map((step) => <tr key={`${step.seq}-${step.type}`}>
      <td>{step.seq}</td><td>{when(step.at)}</td>
      <td>{stepSummary(step, t)} <code dir="ltr" className="ad-code">{step.type}</code></td>
      {reasons && <td>{step.skipped && restoreSkips.includes(step.skipped) ? t(`admin.restore.skip.${step.skipped}`) : step.reason}</td>}
    </tr>)}</tbody>
  </table>;
}

export default function BackupAndRestore() {
  const t = useT();
  const when = useWhen();
  const [report, setReport] = useState<RestoreReport | null>();
  const [journal, setJournal] = useState<JournalCheck>();
  const [failure, setFailure] = useState("");
  const [confirming, setConfirming] = useState(false);
  const [busy, setBusy] = useState(false);
  const invalidated = Object.entries(report?.invalidated ?? {}).map(([what, count]) =>
    t("admin.restore.itemCount", { label: t(`admin.restore.invalidated.${what}`), count }));
  const load = useCallback(() => {
    capability<RestoreReport | null>("workspace.restore.get").then(setReport, (error: unknown) => setFailure(errorText(error)));
    capability<JournalCheck>("workspace.journal.check").then(setJournal, (error: unknown) => setFailure(errorText(error)));
  }, []);
  useEffect(load, [load]);

  async function release() {
    if (!report) return;
    setBusy(true);
    try {
      setReport(await capability<RestoreReport>("workspace.restore.release", { id: report.id }));
      setConfirming(false);
    } catch (error) {
      setFailure(errorText(error));
    } finally {
      setBusy(false);
    }
  }

  return <>
    <h1>{t("admin.restore.title")}</h1>
    <p className="ad-lead">{t("admin.restore.lead")}</p>
    {failure && <p className="ad-error" role="alert">{failure}</p>}
    {report === undefined && !failure && <LoadingBar label={t("admin.loading")}/>}

    {report === null && <section className="ad-section" aria-labelledby="rs-last">
      <h2 id="rs-last">{t("admin.restore.last")}</h2>
      <p className="ad-message">{t("admin.restore.never")}</p>
      <p className="ad-hint">{t("admin.restore.howToBackUp")}<code dir="ltr" className="ad-code ad-cli-block">ows backup --to /backups/nightly --key-file /etc/workspace/backup.key</code></p>
    </section>}

    {report && <section className="ad-section" aria-labelledby="rs-last">
      <h2 id="rs-last">{t("admin.restore.last")}</h2>
      {report.state === "held"
        ? <p className="rg-caution" role="status">{t(report.apart ? "admin.restore.heldApart" : "admin.restore.held")}</p>
        : <p className="ad-message" role="status">{t("admin.restore.released", { when: when(report.releasedAt ?? report.restoredAt), who: report.releasedBy ?? "" })}</p>}
      <table className="ad-table rg-facts" aria-label={t("admin.restore.facts")}>
        <tbody>
          <tr><th scope="row">{t("admin.restore.restoredAt")}</th><td>{when(report.restoredAt)}</td></tr>
          <tr><th scope="row">{t("admin.restore.backup")}</th><td>{when(report.backup.takenAt)} <code dir="ltr" className="ad-code">{report.backup.id}</code></td></tr>
          <tr><th scope="row">{t("admin.restore.apart")}</th><td>{report.apart ? report.apart.address ?? t("admin.restore.yes") : t("admin.restore.no")}</td></tr>
          <tr><th scope="row">{t("admin.restore.journal")}</th><td>{report.journal.source ? t("admin.restore.journalRead", { count: report.journal.read, source: report.journal.source }) : t("admin.restore.noJournal")}</td></tr>
          <tr><th scope="row">{t("admin.restore.invalidated")}</th><td>{displayFormats()?.list(invalidated) ?? invalidated.join(", ")}</td></tr>
          {report.apart && <tr><th scope="row">{t("admin.restore.paused")}</th><td>{displayNumber(report.paused)}</td></tr>}
        </tbody>
      </table>
      {report.journal.problems.length > 0 && <Problems problems={report.journal.problems}/>}
      <h3>{t("admin.restore.applied")}</h3>
      {report.applied.length ? <Steps steps={report.applied} label={t("admin.restore.applied")}/> : <p className="ad-message">{t("admin.restore.noneApplied")}</p>}
      <h3>{t("admin.restore.passedOver")}</h3>
      {report.passedOver.length ? <Steps steps={report.passedOver} label={t("admin.restore.passedOver")} reasons/> : <p className="ad-message">{t("admin.restore.nonePassedOver")}</p>}
      {report.state === "held" && <div className="ad-actions">
        {!confirming
          ? <button type="button" className="ad-button primary" onClick={() => setConfirming(true)}>{t("admin.restore.release")}</button>
          : <div role="group" aria-label={t("admin.restore.release")}>
            <p className="ad-hint">{t("admin.restore.releaseConfirm")}</p>
            <button type="button" className="ad-button primary" disabled={busy} onClick={() => void release()}>{t("admin.restore.releaseNow")}</button>
            <button type="button" className="ad-button" disabled={busy} onClick={() => setConfirming(false)}>{t("admin.restore.cancel")}</button>
          </div>}
      </div>}
    </section>}

    {journal && <section className="ad-section" aria-labelledby="rs-journal">
      <h2 id="rs-journal">{t("admin.restore.journalTitle")}</h2>
      {!journal.target ? <p className="rg-caution">{t("admin.restore.journalNone")}</p> : <>
        <table className="ad-table rg-facts" aria-labelledby="rs-journal">
          <tbody>
            <tr><th scope="row">{t("admin.restore.journalWhere")}</th><td><code dir="ltr" className="ad-code">{journal.target}</code></td></tr>
            <tr><th scope="row">{t("admin.restore.journalEntries")}</th><td>{journal.readable ? displayNumber(journal.entries) : t("admin.restore.journalElsewhere")}</td></tr>
            {journal.last && journal.readable && <tr><th scope="row">{t("admin.restore.journalLast")}</th><td>{t("admin.restore.journalLastEntry", { seq: journal.last.seq, when: when(journal.last.at) })}</td></tr>}
          </tbody>
        </table>
        {journal.problems.length === 0
          ? journal.readable && <p className="ad-message" role="status">{t("admin.restore.journalWhole")}</p>
          : <Problems problems={journal.problems}/>}
      </>}
    </section>}
  </>;
}
