import { useEffect, useState } from "react";
import type { Session } from "@open-workspace/core/api";
import { desktopRoutes, type DesktopPackage } from "@open-workspace/core/desktop";
import { useBrand } from "./brand";
import { desktopAddress, desktopPackages, DesktopRefused, thisComputer } from "./desktop";
import { formatSize } from "./FileDetails";
import { useT } from "./i18n";
import { LoadingBar } from "./ui/LoadingBar";
import { WorkspaceMark } from "./shell";
import { CircleAlert, Monitor, ShieldCheck } from "./ui/icons";

/*
 * Where a person gets the desktop client (DT9; apps/desktop/DESIGN.md, "Giving the client out"): the package for the
 * computer they are at first, the others below it, and the client itself where it is installed already. The packages
 * are those of this workspace's own release, so that the client and the server speak the same protocol.
 */

/** A package's name for people. Which chip a Mac has is not always told, so both are named. */
const label = (entry: DesktopPackage) => `workspace.desktop.for.${entry.system}.${entry.system === "linux" ? entry.kind === "deb" ? "deb" : "archive" : entry.arch}`;

export default function GetDesktop({ who }: { who: Session }) {
  const t = useT();
  const product = useBrand()?.productName ?? t("workspace.brand.name");
  const [packages, setPackages] = useState<DesktopPackage[]>();
  const [here, setHere] = useState<DesktopPackage>();
  const [error, setError] = useState<string>();

  useEffect(() => {
    let shown = true;
    void Promise.all([desktopPackages(), thisComputer()]).then(([found, computer]) => {
      if (!shown) return;
      const fitting = found.filter((entry) => entry.system === computer.system);
      setHere(fitting.find((entry) => entry.arch === computer.arch) ?? fitting[0]);
      setPackages(found);
    });
    return () => { shown = false; };
  }, []);

  async function open() {
    setError(undefined);
    try { window.location.assign(await desktopAddress(who, { approve: true, open: "#/" })); } catch (failure) {
      setError(failure instanceof DesktopRefused ? failure.text : "workspace.desktop.failed");
    }
  }

  if (!packages) return <main><LoadingBar/></main>;
  const link = (entry: DesktopPackage) => <a key={entry.name} href={`${desktopRoutes.packages}/${entry.name}`} download={entry.name}>
    {t(label(entry))}{" "}<span className="desktop-package-size">{formatSize(entry.size)}</span>
  </a>;
  const others = packages.filter((entry) => entry !== here);
  return <main className="sign-in">
    <div className="sign-in-card consent">
      <div>
        <WorkspaceMark size={48}/>
        <h1>{t("workspace.desktop.get")}</h1>
        <p>{t("workspace.desktop.getLead", { product })}</p>
      </div>
      <div className="sign-in-ways">
        {error && <p className="sign-in-error" role="alert"><CircleAlert size={16}/>{t(error)}</p>}
        {!packages.length && <p role="status">{t("workspace.desktop.none")}</p>}
        {here && link(here)}
        {here && <ul className="consent-scopes">
          <li><Monitor size={20}/>{t("workspace.desktop.install")}</li>
          <li><ShieldCheck size={20}/>{t("workspace.desktop.signsIn")}</li>
        </ul>}
        {others.length > 0 && <><h2>{t("workspace.desktop.others")}</h2>{others.map(link)}</>}
        {packages.length > 0 && <button type="button" className="sign-in-text" onClick={() => void open()}>{t("workspace.desktop.installed")}</button>}
      </div>
    </div>
  </main>;
}
