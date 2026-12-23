import { useBrand } from "./brand";
import { useId, useState, type ReactNode } from "react";
import { AuroraStage, BlurTitle, LazyHairlineStage, SpotlightSurface, type HairlineVariant } from "./atmosphere";
import { useT } from "./i18n";
import { InterfaceLanguage } from "./InterfaceLanguage";
import { WorkspaceMark } from "./shell";
import { IconButton } from "./ui/IconButton";
import { CircleAlert, Eye, EyeOff } from "./ui/icons";

/**
 * The architectural split-stage auth shell every step of signing in, joining, recovery, and welcome renders on:
 * an ambient aurora & hairline grid backdrop, a left atmospheric brand showcase with a lazy-loaded interactive
 * isometric HairlineStage, an elevated frosted-glass SpotlightSurface card on the right, and the language switch
 * below. Collapses cleanly into a single column at <= 840px while preserving every existing prop, landmark, and selector.
 */
export function SignInCard({ title, lead, person, error, className, stage = "portal", onSubmit, children }: {
  title: string; lead?: string; person?: string; error?: string; className?: string; stage?: HairlineVariant; onSubmit?: () => void; children: ReactNode;
}) {
  const t = useT();
  const product = useBrand()?.productName ?? t("workspace.brand.name");
  const ways = <>
    {error && <p className="sign-in-error" role="alert"><CircleAlert size={16}/>{t(error)}</p>}
    {children}
  </>;
  return <main className="sign-in sign-in-staged">
    <AuroraStage intensity="standard"/>
    <div className="sign-in-shell">
      <section className="sign-in-showcase" aria-label={t("workspace.brand.showcaseLabel", { product })}>
        <div className="sign-in-brand">
          <WorkspaceMark size={36}/>
          <span className="sign-in-brand-name" dir="auto">{product}</span>
        </div>
        <p className="sign-in-tagline">{t("workspace.brand.positioning")}</p>
        <div className="sign-in-stage">
          <LazyHairlineStage variant={stage}/>
        </div>
        <ul className="sign-in-pillars">
          <li>{t("workspace.brand.pillar.record")}</li>
          <li>{t("workspace.brand.pillar.context")}</li>
          <li>{t("workspace.brand.pillar.sovereign")}</li>
        </ul>
      </section>
      <SpotlightSurface className={`sign-in-card${className ? ` ${className}` : ""}`}>
        <div className="sign-in-head">
          <WorkspaceMark size={44}/>
          <BlurTitle as="h1" text={title}/>
          {lead && <p className="sign-in-lead">{lead}</p>}
          {person && <p className="sign-in-person sign-in-chip">{person}</p>}
        </div>
        {onSubmit
          ? <form className="sign-in-ways" noValidate onSubmit={(event) => { event.preventDefault(); onSubmit(); }}>{ways}</form>
          : <div className="sign-in-ways">{ways}</div>}
      </SpotlightSurface>
    </div>
    <footer className="sign-in-foot">
      <InterfaceLanguage/>
    </footer>
  </main>;
}

/** An outlined field with its label, as Google's password step draws it. */
export function SignInField({ label, value, onChange, type = "text", autoComplete, autoFocus, hint, inputMode, passwordToggle }: {
  label: string; value: string; onChange: (value: string) => void; type?: string; autoComplete?: string; autoFocus?: boolean; hint?: string;
  inputMode?: "text" | "numeric" | "email";
  passwordToggle?: { show: string; hide: string };
}) {
  const id = useId();
  const hintId = `${id}-hint`;
  const [shown, setShown] = useState(false);
  const input = <input id={id} type={passwordToggle && shown ? "text" : type} value={value} autoComplete={autoComplete} autoFocus={autoFocus}
    inputMode={inputMode} spellCheck={false} aria-describedby={hint ? hintId : undefined} onChange={(event) => onChange(event.target.value)}/>;
  return <div className="sign-in-field">
    <label htmlFor={id}>{label}</label>
    {passwordToggle ? <div className="sign-in-password">
      {input}
      <IconButton icon={shown ? Eye : EyeOff} label={shown ? passwordToggle.hide : passwordToggle.show} aria-controls={id}
        onMouseDown={(event) => event.preventDefault()} onClick={() => setShown(!shown)}/>
    </div> : input}
    {hint && <small id={hintId}>{hint}</small>}
  </div>;
}
