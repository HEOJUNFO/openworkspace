import { useEffect, useState } from "react";
import type { ConfigLayer } from "@open-workspace/core/configuration";
import type { EffectiveInterface, InstalledInterfaceMeta } from "@open-workspace/core/interface";
import { useSession } from "@open-workspace/client-core/account";
import type { SetupStepProps } from "@open-workspace/client-core/admin";
import { loadAndInstallPack, persistOrgPack } from "@open-workspace/client-core/boot";
import { callCapability } from "@open-workspace/client-core/capabilities";
import { translateText, useLocale, useT } from "@open-workspace/client-core/i18n";
import { useLanguageChange } from "@open-workspace/client-core/localization";
import { SetupLanguage } from "@open-workspace/client-core/setup";
import { applyPalette, currentPack, installedPackDescriptors, useAppearance } from "@open-workspace/client-core/interface";
import { errorText } from "@open-workspace/client-core/shell";
import { LoadingBar } from "@open-workspace/client-core/ui/LoadingBar";
import { Badge } from "@open-workspace/client-core/ui/Badge";
import { Check } from "@open-workspace/client-core/ui/icons";
import { InterfacePackPreview } from "./InterfacePreview";
import "./interface.css";

interface AdminInterfaceView {
  effective: EffectiveInterface;
  parts: {
    pack: { value: string; source: ConfigLayer; own: string | null; version: number };
    palette: { value: string; source: ConfigLayer; own: string | null; version: number; locked?: string | null };
  };
  installed: readonly InstalledInterfaceMeta[];
}

async function saveLayout(workspace: string, pack: string, palette: string, view?: AdminInterfaceView) {
  const before = view ?? await callCapability<AdminInterfaceView>("admin.interface.get");
  const next = await callCapability<AdminInterfaceView>("admin.interface.update", {
    expectedWorkspace: workspace,
    pack: { value: pack, expectedVersion: before.parts.pack.version },
    palette: { value: palette, expectedVersion: before.parts.palette.version },
  });
  persistOrgPack(next.effective.pack, workspace);
  if (next.effective.pack === currentPack()?.id) {
    applyPalette(next.effective.palette, { locked: Boolean(next.effective.paletteLocked) });
  }
}

/**
 * First-run Setup wizard step for choosing the organization's workspace layout (platformSteps.interface, shown
 * automatically when two or more interface packs are installed). Offers realistic previews with live palette
 * switching while following the viewer's own Light/Dark preference automatically.
 */
export default function SetupInterface({ done, later, prepareLayout }: SetupStepProps) {
  const t = useT();
  const locale = useLocale();
  const workspace = useSession()?.principal?.workspace?.id;
  const previewDark = useAppearance().resolvedTheme === "dark";
  const [view, setView] = useState<AdminInterfaceView>();
  const descriptors = installedPackDescriptors();
  const initial = descriptors.find(pack => pack.id === currentPack()?.id) ?? descriptors[0];
  const [selectedPack, setSelectedPack] = useState(initial?.id ?? "");
  const [selectedPalette, setSelectedPalette] = useState(initial?.defaultPalette ?? "");
  const [busy, setBusy] = useState(false);
  const change = useLanguageChange();
  const changingLanguage = change && change.state !== "failed";
  const [error, setError] = useState<string>();

  const installed = prepareLayout ? descriptors : view?.installed;
  const previewOf = (id: string) => descriptors.find((entry) => entry.id === id)?.preview;

  useEffect(() => {
    if (prepareLayout) return;
    let live = true;
    callCapability<AdminInterfaceView>("admin.interface.get").then(
      (answer) => {
        if (!live) return;
        setView(answer);
        setSelectedPack(answer.parts.pack.value);
        setSelectedPalette(answer.parts.palette.value);
      },
      (refusal) => { if (live) setError(errorText(refusal)); },
    );
    return () => { live = false; };
  }, [prepareLayout]);

  const activePackMeta = installed?.find((entry) => entry.id === selectedPack) ?? installed?.[0];
  const localizedText = (pack: InstalledInterfaceMeta, field: "name" | "description") =>
    pack.translations?.[locale]?.[field] ?? pack[field];

  const choosePack = (pack: InstalledInterfaceMeta) => {
    setSelectedPack(pack.id);
    setError(undefined);
    if (!pack.palettes.some((entry) => entry.id === selectedPalette)) {
      setSelectedPalette(pack.defaultPalette);
    }
  };

  const applyChoice = async () => {
    if (!activePackMeta || busy) return;
    setBusy(true);
    setError(undefined);
    try {
      const validPalette = activePackMeta.palettes.some((entry) => entry.id === selectedPalette)
        ? selectedPalette
        : activePackMeta.defaultPalette;
      if (prepareLayout) {
        if (activePackMeta.id !== currentPack()?.id) await loadAndInstallPack(activePackMeta.id, descriptors);
        applyPalette(validPalette);
        prepareLayout(id => saveLayout(id, activePackMeta.id, validPalette));
      } else if (workspace && view) {
        await saveLayout(workspace, activePackMeta.id, validPalette, view);
        done();
      }
    } catch (failure) {
      setError(errorText(failure));
    } finally {
      setBusy(false);
    }
  };

  const primaryLabel = activePackMeta
    ? t("admin.setup.interface.apply", { pack: localizedText(activePackMeta, "name") })
    : t("admin.save");

  return (
    <div className="setup-step ad-interface-setup">
      {prepareLayout && <SetupLanguage disabled={busy}/>}

      <h1>{t("admin.setup.interface.title")}</h1>
      <p className="setup-lead">{t("admin.setup.interface.description")}</p>

      {!installed && !error && <LoadingBar label={t("admin.loading")}/>}

      {installed && (
        <>
          <div className="ad-interface-grid ad-interface-setup-grid" role="radiogroup" aria-label={t("admin.interface.packHeading")}>
            {installed.map((pack) => {
              const isSelected = pack.id === selectedPack;
              const isCurrent = pack.id === view?.parts.pack.value;
              const cardPalette = isSelected ? selectedPalette : pack.defaultPalette;
              return (
                <button
                  key={pack.id}
                  type="button"
                  role="radio"
                  aria-checked={isSelected}
                  data-testid={`setup-interface-pack-${pack.id}`}
                  className={`ad-interface-card ${isSelected ? "selected" : ""}`}
                  disabled={busy}
                  onClick={() => choosePack(pack)}
                >
                  <div className="ad-interface-preview">
                    <InterfacePackPreview
                      packId={pack.id}
                      packName={pack.name}
                      paletteId={cardPalette}
                      dark={previewDark}
                      fallbackUrl={previewOf(pack.id)}
                    />
                    {isSelected && (
                      <span className="ad-interface-check" aria-hidden>
                        <Check size={14}/>
                      </span>
                    )}
                  </div>
                  <div className="ad-interface-card-body">
                    <div className="ad-interface-card-head">
                      <strong>{localizedText(pack, "name")}</strong>
                      {isCurrent && <Badge tone="primary">{t("admin.interface.active")}</Badge>}
                    </div>
                    <p className="ad-hint">{localizedText(pack, "description")}</p>
                  </div>
                </button>
              );
            })}
          </div>

          {activePackMeta && activePackMeta.palettes.length > 1 && (
            <div className="ad-interface-setup-palettes">
              <span className="ad-interface-setup-palette-label">{t("admin.interface.paletteHeading")}</span>
              <div className="ad-interface-palettes" role="radiogroup" aria-label={t("admin.interface.paletteHeading")}>
                {activePackMeta.palettes.map((palette) => {
                  const isSelected = palette.id === selectedPalette;
                  return (
                    <button
                      key={palette.id}
                      type="button"
                      role="radio"
                      aria-checked={isSelected}
                      data-testid={`setup-interface-palette-${palette.id}`}
                      className={`ad-interface-palette ${isSelected ? "selected" : ""}`}
                      disabled={busy}
                      onClick={() => setSelectedPalette(palette.id)}
                    >
                      <span className="ad-interface-swatch" style={{ background: previewDark && palette.darkSwatch ? palette.darkSwatch : palette.swatch }} aria-hidden/>
                      <span>{translateText(`workspace.appearance.palette.${activePackMeta.id}.${palette.id}`, palette.label)}</span>
                    </button>
                  );
                })}
              </div>
            </div>
          )}
        </>
      )}

      {error && <p className="setup-error" role="alert">{error}</p>}

      <div className="setup-actions">
        {later && (
          <button type="button" className="setup-later" disabled={busy} onClick={later}>
            {t("workspace.setup.later")}
          </button>
        )}
        <button
          type="button"
          className="primary"
          disabled={busy || changingLanguage || !activePackMeta}
          onClick={() => void applyChoice()}
          data-testid="setup-interface-continue"
        >
          {busy ? t("admin.setup.interface.saving") : primaryLabel}
        </button>
      </div>
    </div>
  );
}
