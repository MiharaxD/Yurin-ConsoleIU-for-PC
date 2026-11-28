// Ações de interface independentes da origem (teclado, controle). Direções e "confirmar"
// são entregues à navegação espacial como eventos de teclado; as demais passam por este barramento.
/** `menu` = menu rápido (Guia, F1); `opcoes` = opções do item focado (Menu/Start, F2, tecla de menu). */
export type UiAction = "back" | "tabPrev" | "tabNext" | "menu" | "opcoes";

type Listener = (action: UiAction) => void;
const listeners = new Set<Listener>();

export function emitAction(action: UiAction) {
  listeners.forEach((listener) => listener(action));
}

export function onAction(listener: Listener) {
  listeners.add(listener);
  return () => {
    listeners.delete(listener);
  };
}

// Tipo do último dispositivo usado, para a barra de dicas mostrar os glifos certos.
export type InputDevice = "keyboard" | "xbox" | "playstation" | "nintendo";

let device: InputDevice = "keyboard";
const deviceListeners = new Set<() => void>();

export function setInputDevice(next: InputDevice) {
  if (next === device) return;
  device = next;
  deviceListeners.forEach((listener) => listener());
}

export function getInputDevice() {
  return device;
}

export function subscribeInputDevice(listener: () => void) {
  deviceListeners.add(listener);
  return () => {
    deviceListeners.delete(listener);
  };
}
