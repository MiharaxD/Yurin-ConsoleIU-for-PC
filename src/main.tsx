import React from "react";
import ReactDOM from "react-dom/client";
import { init, setKeyMap } from "@noriginmedia/norigin-spatial-navigation";
import { getCurrentWebviewWindow } from "@tauri-apps/api/webviewWindow";
import "./i18n";
// Inter (SIL OFL 1.1), empacotada localmente pelo @fontsource: só latim, nos pesos da interface.
import "@fontsource/inter/latin-300.css";
import "@fontsource/inter/latin-400.css";
import "@fontsource/inter/latin-600.css";
import "@fontsource/inter/latin-700.css";
import "./styles/tokens.css";
import "./styles/app.css";
import "./styles/screens.css";
import "./styles/menu.css";
import "./styles/teclado.css";
import { startKeyboardInput } from "./input/keyboard";
import { startGamepadInput } from "./input/gamepad";
import { startMouseInput } from "./input/mouse";
import { temNucleo } from "./library/api";
import { carregarConfig } from "./settings/config";
import { startFeedback } from "./feedback/sons";

// O mesmo bundle serve às três janelas: a principal, a do menu rápido ("menu") e a do teclado virtual
// ("teclado"). No navegador, `?menu` ou `?teclado` mostra essas janelas para conferir o visual.
const busca = new URLSearchParams(location.search);
const janela = temNucleo ? getCurrentWebviewWindow().label : busca.has("teclado") ? "teclado" : busca.has("menu") ? "menu" : "main";
const ehMenu = janela === "menu";

// Navegação espacial: setas/Enter reais (keyCode) e os eventos sintéticos do controle (code).
init({ throttle: 0 });
setKeyMap({
  left: [37, "ArrowLeft"],
  up: [38, "ArrowUp"],
  right: [39, "ArrowRight"],
  down: [40, "ArrowDown"],
  enter: [13, "Enter"],
});

// O teclado virtual trata o controle sozinho (e não pega o foco, então não recebe teclas).
if (janela !== "teclado") {
  startKeyboardInput();
  startMouseInput();
  startGamepadInput(ehMenu ? "controle-menu" : "controle");
  startFeedback();
}
// Todas as janelas leem a config: a acessibilidade (tamanho do texto, contraste) vale também no teclado.
void carregarConfig();

const raiz = ReactDOM.createRoot(document.getElementById("root") as HTMLElement);

// Importação dinâmica: a janela do menu não carrega a biblioteca (nem a recarrega a cada sessão).
async function montar() {
  if (janela === "teclado") {
    document.documentElement.classList.add("janela-teclado");
    const { Teclado } = await import("./teclado/Teclado");
    raiz.render(
      <React.StrictMode>
        <Teclado />
      </React.StrictMode>,
    );
    return;
  }
  if (ehMenu) {
    document.documentElement.classList.add("janela-menu");
    const { QuickMenu } = await import("./menu/QuickMenu");
    raiz.render(
      <React.StrictMode>
        <QuickMenu />
      </React.StrictMode>,
    );
    return;
  }
  const [{ default: App }, { atualizarBiblioteca }] = await Promise.all([import("./App"), import("./library/store")]);
  void atualizarBiblioteca();
  raiz.render(
    <React.StrictMode>
      <App />
    </React.StrictMode>,
  );
}

void montar();
