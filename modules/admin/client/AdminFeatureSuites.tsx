import { focusAdminReview } from "@open-workspace/client-core/surface";
import { useCallback, useEffect, useRef, useState } from "react";
import {
  FEATURE_SUITE_CAPABILITIES,
  FEATURE_SUITE_GROUPS,
  planFeatureSuiteToggle,
  type FeatureSuiteGroup,
  type FeatureSuiteId,
  type ResolvedFeatureSuite,
  type ResolvedFeatureSuitesState,
} from "@open-workspace/core/feature-suites";
import { AgentEntryMark } from "@open-workspace/client-core/AgentEntryMark";
import { ImpactDialog } from "./ImpactDialog";
import { refreshSession, useSession } from "@open-workspace/client-core/account";
import type { AdminPageProps } from "@open-workspace/client-core/admin";
import { callCapability, CapabilityRefusal } from "@open-workspace/client-core/capabilities";
import { useT } from "@open-workspace/client-core/i18n";
import { displayFormats } from "@open-workspace/client-core/localization";
import { errorText } from "@open-workspace/client-core/shell";
import { LoadingBar } from "@open-workspace/client-core/ui/LoadingBar";
import { Lock } from "@open-workspace/client-core/ui/icons";
import "./feature-suites.css";

/*
 * Admin › Account › Feature suites (`#/admin/p/workspace.featureSuites`, BP93):
 * Progressive workspace capability control across the registered feature suites.
 * Review the same dependency closure the server applies before updating the launcher.
 */

export default function AdminFeatureSuites(_props: AdminPageProps) {
  const t = useT();
  const workspace = useSession()?.principal?.workspace;
  const [review, setReview] = useState<ResolvedFeatureSuite>();
  const [enabledOnly, setEnabledOnly] = useState(false);
  const [state, setState] = useState<ResolvedFeatureSuitesState>();
  const [loading, setLoading] = useState(true);
  const submitting = useRef(false);
  const [busyId, setBusyId] = useState<FeatureSuiteId | undefined>();
  const [error, setError] = useState("");
  const [notice, setNotice] = useState("");
  const feedback = useRef<HTMLParagraphElement>(null);
  useEffect(() => {
    if (!review && (notice || error)) feedback.current?.scrollIntoView({ block: "nearest" });
  }, [review, notice, error]);

  const load = useCallback(async () => {
    setLoading(true);
    setError("");
    try {
      const res = await callCapability<ResolvedFeatureSuitesState>(FEATURE_SUITE_CAPABILITIES.list, {});
      if (!res.revision) throw new Error(t("admin.conflict"));
      setState(res);
      return res;
    } catch (failure) {
      setState(undefined);
      setError(errorText(failure));
    } finally {
      setLoading(false);
    }
  }, [t]);

  useEffect(() => {
    void load();
  }, [load]);

  const suiteLabel = useCallback(
    (suiteId: FeatureSuiteId, fallback?: string) => {
      const key = `admin.featureSuites.suite.${suiteId}.name`;
      const translated = t(key);
      return translated === key ? (fallback ?? suiteId) : translated;
    },
    [t],
  );

  const suiteSummary = useCallback(
    (suite: ResolvedFeatureSuite) => {
      const key = `admin.featureSuites.suite.${suite.id}.summary`;
      const translated = t(key);
      return translated === key ? suite.summary : translated;
    },
    [t],
  );

  const suiteInclude = useCallback(
    (suiteId: FeatureSuiteId, index: number, fallback: string) => {
      const key = `admin.featureSuites.suite.${suiteId}.include.${index}`;
      const translated = t(key);
      return translated === key ? fallback : translated;
    },
    [t],
  );

  async function handleToggle(suite: ResolvedFeatureSuite, nextEnabled: boolean) {
    if (suite.locked || submitting.current || loading || !state?.revision) return;
    submitting.current = true;
    setBusyId(suite.id);
    setError("");
    setNotice("");
    try {
      const updated = await callCapability<ResolvedFeatureSuitesState>(FEATURE_SUITE_CAPABILITIES.set, {
        suiteId: suite.id,
        enabled: nextEnabled,
        expectedRevision: state.revision,
      });
      await refreshSession();
      const current = await load();
      if (!current) return;
      const mismatch = changes.some(change =>
        current.suites.find(item => item.id === change.suiteId)?.enabled !== change.enabled);
      if (current.revision !== updated.revision || mismatch) {
        setError(t("admin.conflict"));
        return;
      }
      const cascaded = (updated.changedSuites ?? []).filter((id) => id !== suite.id);
      if (cascaded.length > 0) {
        const labels = cascaded.map((id) => suiteLabel(id, updated.suites.find((s) => s.id === id)?.name));
        const names = displayFormats()?.list(labels) ?? labels.join(", ");
        setNotice(
          nextEnabled
            ? t("admin.featureSuites.noticeEnabledCascade", { suite: suiteLabel(suite.id, suite.name), others: names })
            : t("admin.featureSuites.noticeDisabledCascade", { suite: suiteLabel(suite.id, suite.name), others: names }),
        );
      } else {
        setNotice(
          nextEnabled
            ? t("admin.featureSuites.noticeEnabled", { suite: suiteLabel(suite.id, suite.name) })
            : t("admin.featureSuites.noticeDisabled", { suite: suiteLabel(suite.id, suite.name) }),
        );
      }
    } catch (failure) {
      const current = await load();
      if (current) setError(failure instanceof CapabilityRefusal && failure.code === "conflict" ? t("admin.conflict") : errorText(failure));
    } finally {
      setReview(undefined);
      setBusyId(undefined);
      submitting.current = false;
    }
  }

  const changes = review && state ? planFeatureSuiteToggle(state.suites, review.id, !review.enabled) : [];
  const byGroup = (group: FeatureSuiteGroup) =>
    (state?.suites ?? []).filter((suite) => suite.group === group && (!enabledOnly || suite.enabled));

  return (
    <div className="fs-page" data-testid="admin-feature-suites-page">
      <header className="fs-header">
        <h1>{t("admin.featureSuites.title")}</h1>
        <p className="ad-lead">{t("admin.featureSuites.lead")}</p>
      </header>

      {state && !state.modelsConfigured && (
        <div className="fs-banner" role="status" data-testid="feature-suites-no-model-banner">
          <span>
            <AgentEntryMark size={16}/>{" "}
            {t("admin.featureSuites.noModelBanner")}
          </span>
          <a className="ad-button" href="#/admin/p/models.ai/connections">
            {t("admin.noModelPage.action")}
          </a>
        </div>
      )}

      {notice && (
        <p ref={feedback} className="ad-message" role="status" data-testid="feature-suites-notice">
          {notice}
        </p>
      )}
      {error && (
        <p ref={feedback} className="ad-error" role="alert" data-testid="feature-suites-error">
          {error} <button type="button" className="ad-button" disabled={loading} onClick={() => void load()}>{t("admin.review.reload")}</button>
        </p>
      )}
      {loading && !state && (
        <LoadingBar label={t("admin.loading")}/>
      )}

      <label className="ad-switch"><input ref={focusAdminReview} type="checkbox" checked={enabledOnly} onChange={event => setEnabledOnly(event.target.checked)}/>{t("admin.review.onlyEnabled")}</label>
      {state && review && <ImpactDialog title={t("admin.review.title", { name: workspace?.name ?? state.workspace })}
        busy={Boolean(busyId)} action={t(review.enabled ? "admin.review.disable" : "admin.review.enable", { name: suiteLabel(review.id) })}
        onCancel={() => setReview(undefined)} onConfirm={() => void handleToggle(review, !review.enabled)}>
        {changes.map(({ suiteId, enabled }) => {
          const suite = state.suites.find(item => item.id === suiteId)!;
          return <section key={suiteId}>
            <strong>{t(suiteId === review.id ? "admin.review.direct" : "admin.review.related")} · {suiteLabel(suiteId)} → {t(enabled ? "admin.on" : "admin.off")}</strong>
            <p>{suiteSummary(suite)}</p>
            {suite.requires.map(id => <p key={id}>{t("admin.featureSuites.badgeRequires", { suite: suiteLabel(id) })}</p>)}
            {suite.requiresModel && !state.modelsConfigured && <p>{t("admin.featureSuites.badgeRequiresModel")}</p>}
          </section>;
        })}
        <p>{t("admin.review.unchanged")} · {state.suites.filter(s => !changes.some(c => c.suiteId === s.id)).map(s => suiteLabel(s.id)).join(", ")}</p>
        <p>{t("admin.review.visibility")}</p>
      </ImpactDialog>}
      {state && FEATURE_SUITE_GROUPS.map((group) => {
        const items = byGroup(group);
        if (items.length === 0) return null;
        return (
          <section key={group} className="fs-group" data-testid={`feature-suites-group-${group}`}>
            <h2 ref={focusAdminReview} tabIndex={-1} data-review-control={group} className="fs-group-title">{t(`admin.featureSuites.group.${group}`)}</h2>
            <div className="fs-grid">
              {items.map((suite) => {
                const hiddenByNoModel = suite.requiresModel && !state.modelsConfigured;
                return (
                  <article
                    key={suite.id}
                    className={`fs-card ${suite.enabled ? "is-enabled" : ""} ${hiddenByNoModel ? "is-hidden-no-model" : ""}`}
                    data-testid={`feature-suite-card-${suite.id}`}
                    data-enabled={suite.enabled ? "true" : "false"}
                    data-visible={suite.effectiveVisible ? "true" : "false"}
                  >
                    <div className="fs-card-top">
                      <div className="fs-card-title-wrap">
                        <h3 className="fs-card-title">{suiteLabel(suite.id, suite.name)}</h3>
                        <span className="fs-card-id" dir="ltr">{suite.id}</span>
                      </div>
                      <label className={`fs-switch ${suite.locked ? "is-locked" : ""}`}>
                        <input
                          type="checkbox"
                          role="switch"
                          data-testid={`feature-suite-toggle-${suite.id}`}
                          aria-label={t("admin.featureSuites.toggleLabel", { suite: suiteLabel(suite.id, suite.name) })}
                          checked={suite.enabled}
                          disabled={suite.locked || loading || busyId !== undefined}
                          onChange={() => {
                            setNotice("");
                            setError("");
                            setReview(suite);
                          }}
                        />
                        <span>{suite.enabled ? t("admin.on") : t("admin.off")}</span>
                      </label>
                    </div>

                    <p className="fs-summary">{suiteSummary(suite)}</p>

                    <div className="fs-badges">
                      {suite.locked && (
                        <span className="fs-badge fs-badge-locked" data-testid={`feature-suite-locked-${suite.id}`}>
                          <Lock size={14} aria-hidden />
                          {t("admin.featureSuites.badgeLocked")}
                        </span>
                      )}
                      {suite.requires.map((req) => (
                        <span key={req} className="fs-badge fs-badge-requires" data-testid={`feature-suite-requires-${suite.id}-${req}`}>
                          {t("admin.featureSuites.badgeRequires", {
                            suite: suiteLabel(req, state.suites.find((s) => s.id === req)?.name),
                          })}
                        </span>
                      ))}
                      {hiddenByNoModel && (
                        <span className="fs-badge fs-badge-model" data-testid={`feature-suite-requires-model-${suite.id}`}>
                          <AgentEntryMark size={14}/>
                          {t("admin.featureSuites.badgeRequiresModel")}
                        </span>
                      )}
                      {suite.effectiveVisible && !suite.locked && (
                        <span className="fs-badge fs-badge-active">
                          {t("admin.featureSuites.badgeActive")}
                        </span>
                      )}
                    </div>

                    <ul className="fs-includes">
                      {suite.includes.map((bullet, idx) => (
                        <li key={idx}>{suiteInclude(suite.id, idx, bullet)}</li>
                      ))}
                    </ul>
                  </article>
                );
              })}
            </div>
          </section>
        );
      })}
    </div>
  );
}
