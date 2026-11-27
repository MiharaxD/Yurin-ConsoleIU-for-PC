import type { Emulador, ItemArquivo, Jogo, LocalArquivo } from "./api";
import { juntarCaminho } from "../arquivos/caminhos";

// Dados de exemplo só para testar a UI no navegador (`npm run dev`, abrir com `?exemplo`). Nunca entram no app.
const titulos = [
  "Aurora Drift", "Bastião de Cinzas", "Cidade Submersa", "Duna Vermelha", "Ecos do Norte", "Forja Estelar",
  "Guardiões do Vale", "Horizonte Partido", "Ilha das Marés", "Jardim de Ferro", "Labirinto Neon", "Mar de Vidro",
];

const apps = ["Discord", "Spotify"];

const emuladores: Emulador[] = [
  {
    id: 1,
    perfil: "retroarch-snes",
    plataforma: "Super Nintendo",
    executavel: "C:\\Emuladores\\RetroArch\\retroarch.exe",
    argumentos: '-f -L "cores\\snes9x_libretro.dll" {rom}',
    pastaRoms: "D:\\ROMs\\SNES",
    extensoes: "sfc, smc, zip",
    roms: 2,
  },
  {
    id: 2,
    perfil: "duckstation",
    plataforma: "PlayStation",
    executavel: "C:\\Emuladores\\DuckStation\\duckstation-qt-x64-ReleaseLTCG.exe",
    argumentos: "-batch -fullscreen -- {rom}",
    pastaRoms: "D:\\ROMs\\PS1",
    extensoes: "cue, chd, m3u, pbp, iso",
    roms: 1,
  },
];

const roms: [string, number][] = [["Nave Pixelada", 1], ["Reino de 16 Bits", 1], ["Corrida Poligonal", 2]];

export const emuladoresDeExemplo = () => emuladores;

const semArte = { capa: null, banner: null, logo: null, icone: null, cor: null };

const semMetadados = {
  descricao: null,
  generos: [],
  lancamento: null,
  nota: null,
  desenvolvedora: null,
  publicadora: null,
};

const comMetadados = {
  descricao:
    "Pilot a solar sail through a dying star system, racing rival crews for the last habitable moon. Every jump burns fuel you may never get back.",
  generos: ["Racing", "Adventure"],
  lancamento: 1584057600,
  nota: 84,
  desenvolvedora: "Estúdio Exemplo",
  publicadora: "Editora Exemplo",
};

export function jogosDeExemplo(): Jogo[] {
  const agora = Math.floor(Date.now() / 1000);
  const exemplosDeApp = apps.map((titulo, i): Jogo => ({
    id: `exemplo-app:${i}`,
    loja: "app",
    titulo,
    instalado: true,
    favorito: false,
    ultimaPartida: i === 0 ? agora - 600 : null,
    adicionadoEm: agora,
    tempoJogado: i === 0 ? 1800 : 0,
    ...semArte,
    executavel: `C:\\Apps\\${titulo}\\${titulo}.exe`,
    argumentos: null,
    emulador: null,
    plataforma: null,
    ...semMetadados,
  }));
  const exemplosDeRom = roms.map(([titulo, emulador], i): Jogo => ({
    id: `exemplo-rom:${i}`,
    loja: "rom",
    titulo,
    instalado: true,
    favorito: false,
    ultimaPartida: null,
    adicionadoEm: agora,
    tempoJogado: 0,
    ...semArte,
    executavel: null,
    argumentos: null,
    emulador,
    plataforma: emuladores[emulador - 1].plataforma,
    ...semMetadados,
  }));
  const exemplosDeLoja = titulos.map((titulo, i): Jogo => ({
    id: `exemplo:${i}`,
    loja: i === 10 ? "manual" : i === 7 ? "gog" : i === 8 ? "battlenet" : i % 3 === 0 ? "epic" : "steam",
    titulo,
    instalado: i !== 11,
    favorito: i === 4,
    ultimaPartida: i < 3 ? agora - i * 3600 : null,
    adicionadoEm: agora,
    tempoJogado: i < 3 ? (i + 1) * 5400 : 0,
    ...semArte,
    executavel: i === 10 ? "C:\\Jogos\\Labirinto\\labirinto.exe" : null,
    argumentos: null,
    emulador: null,
    plataforma: null,
    ...(i === 0 ? comMetadados : semMetadados),
  }));
  return [...exemplosDeApp, ...exemplosDeRom, ...exemplosDeLoja];
}

/** Locais e pastas de exemplo para a aba Arquivos no navegador. */
export function locaisDeExemplo(): LocalArquivo[] {
  return [
    { tipo: "areaDeTrabalho", nome: "", caminho: String.raw`C:\Users\Exemplo\Desktop`, livre: null, total: null },
    { tipo: "documentos", nome: "", caminho: String.raw`C:\Users\Exemplo\Documents`, livre: null, total: null },
    { tipo: "downloads", nome: "", caminho: String.raw`C:\Users\Exemplo\Downloads`, livre: null, total: null },
    { tipo: "disco", nome: "", caminho: "C:\\", livre: 243_000_000_000, total: 1_000_000_000_000 },
    { tipo: "disco", nome: "Jogos", caminho: "F:\\", livre: 47_000_000_000, total: 500_000_000_000 },
  ];
}

export function pastaDeExemplo(caminho: string): ItemArquivo[] {
  const agora = Math.floor(Date.now() / 1000);
  const item = (nome: string, pasta: boolean, tamanho = 0): ItemArquivo => ({
    nome,
    caminho: juntarCaminho(caminho, nome),
    pasta,
    tamanho,
    modificado: agora - 86_400,
    oculto: false,
  });
  return [
    item("Capturas", true),
    item("Saves", true),
    item("Aurora Drift.zip", false, 734_003_200),
    item("Cosmic Racer (USA).iso", false, 1_468_006_400),
    item("instalador.exe", false, 52_428_800),
    item("leia-me.txt", false, 2_048),
  ];
}
