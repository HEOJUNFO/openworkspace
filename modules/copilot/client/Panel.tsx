import { useEffect, useRef, useState, useSyncExternalStore } from "react";
import { sessionScope, useSession } from "@open-workspace/client-core/account";
import { administers } from "@open-workspace/core/organization";
import type { SidePanelProps } from "@open-workspace/client-core/apps";
import { watchSecretaryRequests } from "@open-workspace/client-core/surface";
import { useT } from "@open-workspace/client-core/i18n";
import { composing } from "@open-workspace/client-core/text";
import {
  ArrowLeft,
  EllipsisVertical,
  History as HistoryIcon,
  Maximize,
  Minimize,
  Plus,
  SlidersHorizontal,
  X,
} from "@open-workspace/client-core/ui/icons";
import { AgentMark } from "./AgentIntro";
import { watchRoute } from "./agent-mark";
import { setupStoreFor } from "./SetupHelp";
import { useAgent } from "./agent-store";
import { BackgroundWork } from "./BackgroundWork";
import { Conversation } from "./Conversation";
import { History } from "./History";
import { openFullPage } from "./page-navigation";
import { startOver } from "./store";
import "./copilot.css";

type PanelView = "conversation" | "history" | "setup";

function adminRoute() {
  const route = location.hash.split("?")[0];
  if (route === "#/admin/p/copilot.setup") return "bookmark";
  return route === "#/admin" || route.startsWith("#/admin/") ? "admin" : undefined;
}

export default function Panel({ close, expanded, toggleExpand }: SidePanelProps) {
  const t = useT();
  const { agent } = useAgent();
  const who = useSession();
  const route = useSyncExternalStore(watchRoute, adminRoute);
  const principal = who?.principal;
  const setupScope = route && (principal?.scopes.includes("admin") || administers(principal?.workspace?.role)) ? sessionScope(who) : undefined;
  const [selected, setView] = useState<PanelView>(route === "bookmark" ? "setup" : "conversation");
  const view = selected === "setup" && !setupScope ? "conversation" : selected;
  const setupButton = useRef<HTMLButtonElement>(null);
  const backButton = useRef<HTMLButtonElement>(null);
  const focusSetup = useRef(false);
  useEffect(() => {
    if (!focusSetup.current) return;
    focusSetup.current = false;
    (view === "setup" ? backButton : setupButton).current?.focus();
  }, [view]);
  useEffect(() => {
    if (route === "bookmark") setView("setup");
    else if (!setupScope) setView(current => current === "setup" ? "conversation" : current);
  }, [route, setupScope]);
  const [toolsOpen, setToolsOpen] = useState(false);
  const [toolsMenu, setToolsMenu] = useState<HTMLDivElement | null>(null);
  const toolsRef = useRef<HTMLDivElement>(null);
  useEffect(() => watchSecretaryRequests(() => { setToolsOpen(false); setView("conversation"); }), []);

  useEffect(() => {
    if (!toolsOpen) return;
    const onPointerDown = (event: PointerEvent) => {
      if (!toolsRef.current?.contains(event.target as Node)) setToolsOpen(false);
    };
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key !== "Escape" || event.defaultPrevented || composing(event)) return;
      event.preventDefault();
      event.stopPropagation();
      setToolsOpen(false);
      toolsRef.current?.querySelector("button")?.focus();
    };
    document.addEventListener("pointerdown", onPointerDown);
    document.addEventListener("keydown", onKeyDown);
    return () => {
      document.removeEventListener("pointerdown", onPointerDown);
      document.removeEventListener("keydown", onKeyDown);
    };
  }, [toolsOpen]);

  const openFullCopilot = () => {
    setToolsOpen(false);
    openFullPage();
    close();
  };

  return <div className="cp-panel" data-expanded={expanded ? "true" : undefined}>
    <header className="cp-header">
      {view === "conversation"
        ? <span className="cp-mark"><AgentMark/></span>
        : <button ref={backButton} type="button" className="cp-icon" aria-label={t("copilot.back")} title={t("copilot.back")} onClick={() => {
          focusSetup.current = view === "setup";
          setView("conversation");
        }}><ArrowLeft size={20} aria-hidden/></button>}
      <h2 className="cp-title">{view === "setup" ? t("copilot.setup.help.open") : view === "history" ? t("copilot.conversations") : agent?.name ?? t("copilot.panelTitle")}</h2>
      {view === "conversation" && <div className="cp-header-actions">
        <button type="button" className="cp-icon" aria-label={t("copilot.newConversation")} title={t("copilot.newConversation")} onClick={startOver}><Plus size={20} aria-hidden/></button>
        <button type="button" className="cp-icon" aria-label={t("copilot.conversations")} title={t("copilot.conversations")} onClick={() => setView("history")}><HistoryIcon size={20} aria-hidden/></button>
        <div className="cp-menu-wrap" ref={toolsRef}>
          <button
            type="button"
            className="cp-icon"
            aria-label={t("copilot.tools.menu")}
            title={t("copilot.tools.menu")}
            aria-haspopup="menu"
            aria-expanded={toolsOpen}
            onClick={() => setToolsOpen((open) => !open)}
          >
            <EllipsisVertical size={20} aria-hidden/>
          </button>
          {toolsOpen && <div ref={setToolsMenu} className="cp-popover-menu" role="menu" aria-label={t("copilot.tools.menu")}>
            <button type="button" role="menuitem" className="cp-menu-item"
              onClick={() => { close(); location.hash = "#/agent/profile"; }}>
              <SlidersHorizontal size={16} aria-hidden/>
              <span>{t("workspace.settings")}</span>
            </button>
          </div>}
        </div>
      </div>}
      {expanded && toggleExpand ? (
        <button type="button" className="cp-icon" aria-label={t("copilot.dockToSide")} title={t("copilot.dockToSide")} onClick={toggleExpand}>
          <Minimize size={20} aria-hidden/>
        </button>
      ) : view === "conversation" && (
        <button type="button" className="cp-icon" aria-label={t("copilot.tools.openFull")} title={t("copilot.tools.openFull")} onClick={openFullCopilot}>
          <Maximize size={20} aria-hidden/>
        </button>
      )}
      <button type="button" className="cp-icon" aria-label={t("copilot.close")} title={t("copilot.close")} onClick={close}><X size={20} aria-hidden/></button>
    </header>
    {view === "conversation" && <>
      {setupScope && <button ref={setupButton} type="button" className="cp-chip cp-setup-shortcut" onClick={() => {
        focusSetup.current = true;
        setView("setup");
      }}>
        <SlidersHorizontal size={18} aria-hidden/>{t("copilot.setup.help.open")}
      </button>}
      <BackgroundWork onOpen={close}/>
      <Conversation admin={Boolean(route)} wide={expanded} tools={toolsMenu ? { menu: toolsMenu, close: () => setToolsOpen(false) } : undefined}/>
    </>}
    {view === "setup" && setupScope && <Conversation key={setupScope} setupStore={setupStoreFor(setupScope)}/>}
    {view === "history" && <div className="cp-pane"><History onOpen={() => setView("conversation")}/></div>}
  </div>;
}
