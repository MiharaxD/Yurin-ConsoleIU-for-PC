// Tira as fotos do README (docs/imagens/*.jpg) com o Edge headless, sem abrir janela nem roubar o foco.
// Precisa da UI rodando no navegador: `npm run dev` (ou o preview "ui"), porta 1420, com os jogos de exemplo.
// Uso: node scripts/capturar-telas.mjs [pasta-de-saída]   (padrão: docs/imagens)
// O Edge é procurado nos caminhos padrão do Windows; para outro navegador Chromium, defina NAVEGADOR.
import { spawn } from "node:child_process";
import { existsSync, mkdirSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

const SAIDA = process.argv[2] ?? join("docs", "imagens");
const BASE = process.env.YURIN_URL ?? "http://localhost:1420/";
const PORTA = 9333;
const CANDIDATOS = [
  process.env.NAVEGADOR,
  join(process.env["ProgramFiles(x86)"] ?? "", "Microsoft", "Edge", "Application", "msedge.exe"),
  join(process.env.ProgramFiles ?? "", "Microsoft", "Edge", "Application", "msedge.exe"),
].filter(Boolean);
const navegador = CANDIDATOS.find((c) => existsSync(c));
if (!navegador) throw new Error("Edge não encontrado; defina NAVEGADOR com o caminho de um navegador Chromium.");

try {
  await fetch(BASE);
} catch {
  throw new Error(`A UI não respondeu em ${BASE}. Rode \`npm run dev\` antes.`);
}

mkdirSync(SAIDA, { recursive: true });
const processo = spawn(
  navegador,
  [
    "--headless=new",
    "--disable-gpu",
    "--hide-scrollbars",
    "--mute-audio",
    `--remote-debugging-port=${PORTA}`,
    `--user-data-dir=${join(tmpdir(), "yurin-capturas")}`,
    "--window-size=1920,1080",
    "about:blank",
  ],
  { stdio: "ignore" },
);

const esperar = (ms) => new Promise((r) => setTimeout(r, ms));
let pagina;
for (let i = 0; i < 50 && !pagina; i++) {
  await esperar(200);
  try {
    const lista = await (await fetch(`http://127.0.0.1:${PORTA}/json`)).json();
    pagina = lista.find((t) => t.type === "page");
  } catch {}
}
if (!pagina) throw new Error("O navegador headless não abriu a porta de depuração.");

// Protocolo de depuração do Chromium (CDP) por WebSocket.
const ws = new WebSocket(pagina.webSocketDebuggerUrl);
await new Promise((r) => ws.addEventListener("open", r));
let id = 0;
const pendentes = new Map();
ws.addEventListener("message", (e) => {
  const m = JSON.parse(e.data);
  if (m.id && pendentes.has(m.id)) {
    pendentes.get(m.id)(m);
    pendentes.delete(m.id);
  }
});
const cdp = (method, params = {}) =>
  new Promise((r) => {
    const n = ++id;
    pendentes.set(n, r);
    ws.send(JSON.stringify({ id: n, method, params }));
  });
const avaliar = (expr) => cdp("Runtime.evaluate", { expression: expr, awaitPromise: true });

await cdp("Emulation.setDeviceMetricsOverride", { width: 1920, height: 1080, deviceScaleFactor: 1, mobile: false });
await cdp("Page.enable");

async function abrir(caminho) {
  await cdp("Page.navigate", { url: BASE + caminho });
  await esperar(2500);
}
async function foto(nome) {
  await esperar(900); // deixa transições de foco e fundo terminarem
  const { result } = await cdp("Page.captureScreenshot", { format: "jpeg", quality: 88 });
  writeFileSync(join(SAIDA, `${nome}.jpg`), Buffer.from(result.data, "base64"));
  console.log("foto:", join(SAIDA, `${nome}.jpg`));
}
const clicarAba = (i) => avaliar(`document.querySelectorAll('.tab')[${i}].click()`);
const tecla = (key) => avaliar(`window.dispatchEvent(new KeyboardEvent('keydown',{key:'${key}',code:'${key}',bubbles:true}))`);

// Início com o jogo em foco e o hub aberto embaixo.
await abrir("?exemplo");
await foto("inicio");

// Outro jogo: o fundo e o hub mudam junto.
await tecla("ArrowRight");
await esperar(400);
await tecla("ArrowRight");
await foto("inicio-outro-jogo");

// Painel de opções do jogo focado (o mesmo do botão Menu/Start).
await avaliar(
  `document.querySelector('.ladrilho.focused .ladrilho-arte').dispatchEvent(new MouseEvent('contextmenu',{bubbles:true,cancelable:true,button:2}))`,
);
await foto("opcoes");
await tecla("Escape");
await esperar(400);

await clicarAba(1);
await foto("biblioteca");

await clicarAba(5);
await foto("configuracoes");

await abrir("?menu&exemplo");
await foto("menu-rapido");

await abrir("?teclado");
await foto("teclado");

ws.close();
processo.kill();
process.exit(0);
