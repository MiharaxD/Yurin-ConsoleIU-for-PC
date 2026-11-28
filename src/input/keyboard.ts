import { emitAction, setInputDevice, type UiAction } from "./actions";

// Setas e Enter são tratados direto pela navegação espacial; aqui ficam só as outras ações.
const KEY_ACTIONS: Record<string, UiAction> = {
  Escape: "back",
  Backspace: "back",
  KeyQ: "tabPrev",
  PageUp: "tabPrev",
  KeyE: "tabNext",
  PageDown: "tabNext",
  F1: "menu",
  F2: "opcoes",
  ContextMenu: "opcoes",
};

export function startKeyboardInput() {
  const handler = (event: KeyboardEvent) => {
    if (!event.isTrusted) return; // eventos sintéticos vêm do controle
    setInputDevice("keyboard");
    // Digitando num campo de texto, só Esc sai; Backspace, Q e E pertencem ao texto.
    const target = event.target as HTMLElement | null;
    const digitando = target?.matches?.("input, textarea") ?? false;
    if (digitando && event.code !== "Escape") return;
    const action = KEY_ACTIONS[event.code];
    if (!action || event.repeat) return;
    event.preventDefault();
    emitAction(action);
  };
  window.addEventListener("keydown", handler);
  return () => window.removeEventListener("keydown", handler);
}
