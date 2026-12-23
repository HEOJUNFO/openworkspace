import { useEffect, useRef, type MouseEvent, type PointerEvent } from "react";
import { Backspace as BackspaceIcon } from "@open-workspace/client-core/ui/icons";
import { useT } from "@open-workspace/client-core/i18n";

const keys = [
  ["1", ""], ["2", "ABC"], ["3", "DEF"],
  ["4", "GHI"], ["5", "JKL"], ["6", "MNO"],
  ["7", "PQRS"], ["8", "TUV"], ["9", "WXYZ"],
  ["*", ""], ["0", "+"], ["#", ""],
];

// Preserve button activation by keyboard and assistive technology. A long press
// consumes only the pointer click which follows it.
function usePress(press: () => void, hold?: () => void) {
  const timeout = useRef<ReturnType<typeof setTimeout> | undefined>(undefined);
  const held = useRef(false);
  const cancel = () => clearTimeout(timeout.current);
  useEffect(() => cancel, []);
  function start(event: PointerEvent<HTMLButtonElement>) {
    if (!event.isPrimary || event.button !== 0) return;
    cancel();
    held.current = false;
    if (hold) timeout.current = setTimeout(() => { held.current = true; hold(); }, 500);
  }
  return {
    onPointerDown: start, onPointerLeave: cancel, onPointerUp: cancel, onPointerCancel: cancel,
    onClick(event: MouseEvent<HTMLButtonElement>) {
      if (event.detail === 0 || !held.current) press();
      held.current = false;
    },
  };
}

export function Keypad({ press, plus, autoFocus }: { press(key: string): void; plus?: () => void; autoFocus?: boolean }) {
  const t = useT();
  const zero = usePress(() => press("0"), plus);
  return <div className="mp-keys" role="group" aria-label={t("meet.phone.keypad")} dir="ltr">
    {keys.map(([digit, letters]) => <button key={digit} type="button" autoFocus={autoFocus && digit === "1"} aria-label={digit}
      title={digit === "0" && plus ? t("meet.phone.plus") : undefined}
      {...(digit === "0" ? zero : { onClick: () => press(digit) })}>
      <span className="mp-digit">{digit === "*" ? "∗" : digit}</span>
      <span className="mp-letters" aria-hidden="true">{digit === "0" && !plus ? "" : letters}</span>
    </button>)}
  </div>;
}

export function Backspace({ erase, clear }: { erase(): void; clear(): void }) {
  const t = useT();
  const events = usePress(erase, clear);
  return <button type="button" className="mp-phone-icon mp-backspace" aria-label={t("meet.phone.erase")}
    title={t("meet.phone.clearNumber")} {...events}>
    <BackspaceIcon size={24}/>
  </button>;
}
