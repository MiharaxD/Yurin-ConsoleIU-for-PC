import { emitAction, setInputDevice } from "./actions";

// Mouse: o clique e o "passar por cima" são tratados nos componentes focáveis.
// Aqui ficam o botão "voltar" lateral do mouse e o cursor, que some ao usar o controle.
export function startMouseInput() {
  const onMove = () => {
    document.body.classList.remove("hide-cursor");
    setInputDevice("keyboard");
  };
  const onMouseUp = (event: MouseEvent) => {
    if (event.button === 3) {
      event.preventDefault();
      emitAction("back");
    }
  };
  window.addEventListener("mousemove", onMove);
  window.addEventListener("mouseup", onMouseUp);
  return () => {
    window.removeEventListener("mousemove", onMove);
    window.removeEventListener("mouseup", onMouseUp);
  };
}

export function hideCursor() {
  document.body.classList.add("hide-cursor");
}
