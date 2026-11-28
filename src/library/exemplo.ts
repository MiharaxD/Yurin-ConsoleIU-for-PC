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

/**
 * Arte abstrata gerada (SVG em data URL) para os primeiros jogos de exemplo: deixa conferir no navegador o fundo
 * pela arte, o dissolve e a cor de destaque. Sem imagem de terceiros.
 */
function arteDeExemplo(i: number) {
  const h = (i * 47 + 200) % 360;
  const svg = (w: number, alt: number) =>
    "data:image/svg+xml;utf8," +
    encodeURIComponent(
      `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 ${w} ${alt}">` +
        `<defs><linearGradient id="g" x1="0" y1="0" x2="1" y2="1">` +
        `<stop offset="0" stop-color="hsl(${h} 70% 55%)"/><stop offset="1" stop-color="hsl(${(h + 60) % 360} 60% 18%)"/>` +
        `</linearGradient></defs><rect width="100%" height="100%" fill="url(#g)"/>` +
        `<circle cx="${w * 0.72}" cy="${alt * 0.35}" r="${Math.min(w, alt) * 0.28}" fill="hsl(${(h + 180) % 360} 80% 70% / 0.55)"/>` +
        `<path d="M0 ${alt * 0.78} Q ${w * 0.4} ${alt * 0.55} ${w} ${alt * 0.8} V ${alt} H 0 Z" fill="hsl(${h} 40% 10% / 0.8)"/></svg>`,
    );
  const cor = `hsl(${h} 70% 60%)`;
  return { capa: svg(600, 900), banner: svg(1920, 1080), logo: null, icone: null, cor };
}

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
    ...(i < 6 ? arteDeExemplo(i) : semArte),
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
