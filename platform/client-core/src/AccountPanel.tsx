import { useEffect, useState, type ReactNode } from "react";
import type { Session, User } from "@open-workspace/core/api";
import { personalOnboardingCapabilities, type PersonalOnboardingView } from "@open-workspace/core/setup";
import { answerInvitation, sessionScope, signOut, switchWorkspace, useSession } from "./account";
import { Avatar } from "./AccountMenu";
import { AppearanceSection } from "./AppearanceControl";
import { appById, notificationStream, onboardingFor, personalSettingsRoute, turnedOff } from "./apps";
import { DoNotDisturbEntry } from "./ui/DoNotDisturb";
import { callCapability } from "./capabilities";
import { desktopAddress, desktopConnected, desktopPackages, DesktopRefused, thisComputer } from "./desktop";
import { openFeedbackDialog } from "./feedback/trigger";
import { formFactorChoice, setFormFactor, useFormFactor } from "./formFactor";
import { useT } from "./i18n";
import {
  accountDisplayName,
  formatIdentityDetails,
  hasWorkspaceAccounts,
  useSelfIdentity,
  workspaceRoleMessage,
} from "./self-identity";
import { AppDisplayName, appPath, errorText } from "./shell";
import { filesPlace } from "./storage";
import {
  Building,
  Check,
  ChevronRight,
  CircleHelp,
  Compass,
  ListChecks,
  LogOut,
  MailPlus,
  MessageSquarePlus,
  Monitor,
  Settings,
  Smartphone,
  Terminal,
  X,
} from "./ui/icons";

function FirstTimeSetup({ who }: { who: Session }) {
  const t = useT();
  const [progress, setProgress] = useState<PersonalOnboardingView>();
  useEffect(() => {
    let active = true;
    void callCapability<PersonalOnboardingView>(personalOnboardingCapabilities.get.id, {}).then(
      view => { if (active) setProgress(view); },
      () => {},
    );
    return () => { active = false; };
  }, []);

  if (!progress || progress.state === "completed") return null;
  const { visibleSteps } = onboardingFor(who, who.principal?.workspace?.role === "guest");
  const remaining = progress.remainingSteps.filter(step => visibleSteps.includes(step)).length;
  if (!remaining) return null;
  const label = t("workspace.onboarding.menuEntry");
  const countLabel = t("workspace.onboarding.remaining", { count: remaining });
  return <a className="account-row" href="#/onboarding" aria-label={label} aria-description={countLabel} title={countLabel}>
    <ListChecks size={20}/>
    <span className="account-row-label">{label}</span>
    <b className="account-setup-count" aria-hidden>{remaining}</b>
    <ChevronRight size={16} className="account-chevron ow-mirror"/>
  </a>;
}

/** Keep quick actions here. Personal preferences and module pages live in AccountShell. */
export default function AccountPanel({ workspaceItem, children }: { workspaceItem?: ReactNode; children?: ReactNode }) {
  const t = useT();
  const who = useSession();
  const [failure, setFailure] = useState("");
  const [opening, setOpening] = useState(false);
  const withAccounts = hasWorkspaceAccounts(who);
  const user: User = who?.principal?.user ?? { id: "local-user", name: "Local user" };
  // The local person's name is a description, so it is said in the reader's language. A real name is not.
  const name = accountDisplayName(user, withAccounts, t);
  const current = who?.principal?.workspace;
  const connect = appById("connect");
  const roleKey = workspaceRoleMessage(current?.role);
  const roleLabel = roleKey ? t(roleKey) : undefined;
  const selfIdentity = useSelfIdentity(who);
  const detailLine = formatIdentityDetails(selfIdentity);
  const others = (who?.workspaces ?? []).filter((workspace) => workspace.id !== current?.id);
  const invitations = who?.invitations ?? [];
  const attempt = (work: Promise<unknown>) => void work.catch((error: unknown) => setFailure(errorText(error)));

  // Until a computer was connected from this browser, the menu offers the client where there is one for this system.
  const [offered, setOffered] = useState(false);
  useEffect(() => {
    if (!withAccounts || desktopConnected()) return;
    let shown = true;
    void Promise.all([desktopPackages(), thisComputer()]).then(([packages, { system }]) => { if (shown) setOffered(packages.some((entry) => entry.system === system)); });
    return () => { shown = false; };
  }, [withAccounts]);

  /** The place on the screen in the desktop client on this computer (DT1): the client asks before it connects. */
  async function openInDesktop() {
    setFailure("");
    try {
      const address = await desktopAddress(who!, { approve: true, open: window.location.hash || "#/" });
      setOpening(true);
      window.location.assign(address);
    } catch (error) {
      setOpening(false);
      setFailure(t(error instanceof DesktopRefused ? error.text : "workspace.desktop.failed"));
    }
  }

  // On a phone, the desktop arrangement can be asked for, as Google's pages offer "Desktop version", and given up again.
  const form = useFormFactor();
  const fixed = formFactorChoice() !== "auto";
  const switcher = form === "mobile"
    ? <button type="button" className="account-row" onClick={() => setFormFactor("desktop")}><Monitor size={20}/>{t("workspace.desktopVersion")}</button>
    : fixed && <button type="button" className="account-row" onClick={() => setFormFactor("auto")}><Smartphone size={20}/>{t("workspace.mobileVersion")}</button>;

  return (
    <div className="account-panel">
      <div className="account-person">
        <Avatar user={user} name={name} size={52}/>
        <div className="account-person-meta">
          <strong>{name}</strong>
          <span>{user.email ?? t(filesPlace().name)}</span>
          {withAccounts && (
            <div className="account-person-head">
              {current && <span className="account-organization"><Building size={14}/>{current.name}</span>}
              <span className="account-pill">{roleLabel ?? t("workspace.account.signedIn")}</span>
            </div>
          )}
          {withAccounts && detailLine && (
            <div className="account-person-details" title={detailLine}>{detailLine}</div>
          )}
        </div>
        <button type="button" className="account-close" aria-label={t("workspace.close")} title={t("workspace.close")}><X size={20}/></button>
      </div>

      {/* Keep the rows under the pointer in place while the notification overlay loads. */}
      {workspaceItem ?? (current && notificationStream(who?.servicesOff) && <DoNotDisturbEntry until={null}/>)}
      {children}
      {current ? <>
        <div className="account-quick" role="group" aria-label={t("workspace.account.quickActions")}>
          {withAccounts && who && <FirstTimeSetup key={sessionScope(who)} who={who}/>}
          <a className="account-row" href={`#${personalSettingsRoute}`}>
            <Settings size={20}/>
            <span className="account-row-label">{t("workspace.settings")}</span>
            <ChevronRight size={16} className="account-chevron ow-mirror"/>
          </a>
          {connect?.account?.(current) && !turnedOff(connect, who?.servicesOff) && (
            <a className="account-row" href={appPath(connect)}>
              <Terminal size={20}/>
              <span className="account-row-label"><AppDisplayName app={connect}/></span>
              <ChevronRight size={16} className="account-chevron ow-mirror"/>
            </a>
          )}
          {withAccounts && form !== "mobile" && desktopConnected() && (
            <button type="button" className="account-row" onClick={() => void openInDesktop()}>
              <Monitor size={20}/>
              <span className="account-row-label">{t("workspace.desktop.open")}</span>
            </button>
          )}
          {offered && form !== "mobile" && (
            <a className="account-row" href="#/desktop">
              <Monitor size={20}/>
              <span className="account-row-label">{t("workspace.desktop.get")}</span>
              <ChevronRight size={16} className="account-chevron ow-mirror"/>
            </a>
          )}
        </div>
        {opening && <p className="account-note" role="status">{t("workspace.desktop.opening")}</p>}
        <AppearanceSection compact themeOnly/>
      </> : <AppearanceSection/>}

      {withAccounts && others.length > 0 && <div className="account-group" role="group" aria-label={t("workspace.organizations")}>
        <h3>{t("workspace.switchOrganization")}</h3>
        {current && <span className="account-row current" aria-current="true"><Check size={20}/><span className="account-row-label">{current.name}</span></span>}
        {others.map((workspace) => <button key={workspace.id} type="button" className="account-row" onClick={() => attempt(switchWorkspace(workspace.id))}>
          <Building size={20}/><span className="account-row-label">{workspace.name}</span>
        </button>)}
      </div>}

      {invitations.map((invitation) => <div key={invitation.id} className="account-invitation" role="group" aria-label={t("workspace.invitationTo", { name: invitation.workspaceName })}>
        <MailPlus size={20}/>
        <p>{t("workspace.invitedBy", { name: invitation.invitedByName, organization: invitation.workspaceName })}</p>
        <div>
          <button type="button" className="account-text" onClick={() => attempt(answerInvitation(invitation, false))}>{t("workspace.decline")}</button>
          <button type="button" className="account-text primary" onClick={() => attempt(answerInvitation(invitation, true))}>{t("workspace.join")}</button>
        </div>
      </div>)}

      {failure && <p className="account-note" role="alert">{failure}</p>}

      <div className="account-section">
        <div className="account-card" role="group" aria-label={t("workspace.account.section.help")}>
          <a className="account-row" href="#/help" data-testid="account-menu-help-centre">
            <CircleHelp size={20}/>
            <span className="account-row-label">{t("workspace.help.title")}</span>
          </a>
          <a className="account-row" href="#/help?tab=guides" data-testid="account-menu-getting-started">
            <Compass size={20}/>
            <span className="account-row-label">{t("workspace.help.gettingStartedMenu")}</span>
          </a>
          <button
            type="button"
            className="account-row"
            data-testid="account-menu-send-feedback"
            onClick={() => openFeedbackDialog()}
          >
            <MessageSquarePlus size={20}/>
            <span className="account-row-label">{t("workspace.productFeedback.menuEntry")}</span>
          </button>
        </div>
      </div>

      {!withAccounts && <p className="account-note">{t("workspace.thisWorkspaceHasNoAccountsEveryone")}</p>}

      {(withAccounts || switcher) && (
        <div className="account-footer">
          {switcher}
          {withAccounts && (
            <button type="button" className="account-row destructive" onClick={() => void signOut()}>
              <LogOut size={20}/>{t("workspace.signOut")}
            </button>
          )}
        </div>
      )}
    </div>
  );
}
