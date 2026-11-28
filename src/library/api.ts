import { convertFileSrc, invoke, isTauri } from "@tauri-apps/api/core";

export type Loja = "steam" | "epic" | "gog" | "ea" | "ubisoft" | "battlenet" | "manual" | "app" | "rom";
export type TipoArte = "capa" | "banner" | "logo" | "icone";

export type Jogo = {
  id: string;
  loja: Loja;
  titulo: string;
  instalado: boolean;
  favorito: boolean;
  /** Segundos desde 1970 (UTC). */
  ultimaPartida: number | null;
  adicionadoEm: number;
  /** Segundos jogados. */
  tempoJogado: number;
  /** Caminhos absolutos no disco; use `urlDaArte` para exibir. */
  capa: string | null;
  banner: string | null;
  logo: string | null;
  icone: string | null;
  /** Cor de destaque tirada da capa (`#rrggbb`). */
  cor: string | null;
  /** Só jogos manuais. */
  executavel: string | null;
  argumentos: string | null;
  /** Só ROMs: emulador que abre e nome da plataforma. */
  emulador: number | null;
  plataforma: string | null;
  /** Metadados do IGDB; vazios até a busca. */
  descricao: string | null;
  generos: string[];
  /** Segundos desde 1970 (UTC). */
  lancamento: number | null;
  /** 0 a 100. */
  nota: number | null;
  desenvolvedora: string | null;
  publicadora: string | null;
};

/** Perfil pronto de emulador (argumentos e extensões sugeridos). */
export type PerfilEmulador = {
  id: string;
  emulador: string;
  plataforma: string;
  /** Nome usual do executável. */
  executavel: string;
  argumentos: string;
  extensoes: string;
};

export type DadosEmulador = {
  /** Id de um perfil pronto ou `personalizado`. */
  perfil: string;
  plataforma: string;
  executavel: string;
  /** Modelo com `{rom}`, trocado pelo caminho da ROM entre aspas. */
  argumentos: string;
  pastaRoms: string;
  /** Separadas por vírgula; com ponto, casa o nome inteiro (ex.: `eboot.bin`). */
  extensoes: string;
};

export type Emulador = DadosEmulador & { id: number; roms: number };

export const PERFIL_PERSONALIZADO = "personalizado";

/** Largura e altura 0 quando a fonte não informa. */
export type OpcaoArte = {
  url: string;
  miniatura: string;
  largura: number;
  altura: number;
  fonte: "steamgriddb" | "screenscraper";
};

/** Credenciais do ScreenScraper: as de desenvolvedor são obrigatórias; a conta do usuário dá mais cota. */
export type CredenciaisScreenScraper = {
  devid: string;
  devpassword: string;
  ssid: string | null;
  sspassword: string | null;
};

/** Jogos instalados por loja; `null` quando a loja não está instalada no PC. */
export type ResumoImportacao = { lojas: Partial<Record<Loja, number | null>>; roms: number };

// Fora do Tauri (`npm run dev`) não há núcleo Rust: a biblioteca fica vazia e as ações não fazem nada.
export const temNucleo = isTauri();

const comExemplo = import.meta.env.DEV && new URLSearchParams(location.search).has("exemplo");

/** Só chama o núcleo dentro do Tauri; no navegador devolve `semNucleo`. */
function chamar<T>(comando: string, args: Record<string, unknown> | undefined, semNucleo: T): Promise<T> {
  return temNucleo ? invoke<T>(comando, args) : Promise.resolve(semNucleo);
}

/** No navegador só passa a arte gerada dos exemplos (`data:`); no app, converte o caminho do disco. */
export const urlDaArte = (caminho: string | null) =>
  !caminho ? null : temNucleo ? convertFileSrc(caminho) : caminho.startsWith("data:") ? caminho : null;

export const listarJogos = async (): Promise<Jogo[]> => {
  if (temNucleo) return invoke<Jogo[]>("listar_jogos");
  return comExemplo ? (await import("./exemplo")).jogosDeExemplo() : [];
};

export const importarLojas = () => chamar<ResumoImportacao>("importar_lojas", undefined, { lojas: {}, roms: 0 });
/** Jogos possuídos por loja (Steam pela chave da Web API, GOG pelo Galaxy); `null` sem conta. */
export type ResumoContas = { lojas: Partial<Record<Loja, number | null>> };
export const importarContas = () => chamar<ResumoContas>("importar_contas", undefined, { lojas: {} });
export const instalarJogoNoNucleo = (id: string) => chamar("instalar_jogo", { id }, undefined);
export const steamConfigurado = () => chamar("steam_configurado", undefined, false);
export const definirChaveSteam = (chave: string | null) => chamar("definir_chave_steam", { chave }, undefined);
export const completarArtes = () => chamar("completar_artes", undefined, 0);
export const igdbConfigurado = () => chamar("igdb_configurado", undefined, false);
/** Client ID e Client Secret de um app da Twitch; `null` apaga. */
export const definirCredenciaisIgdb = (credenciais: { clientId: string; clientSecret: string } | null) =>
  chamar("definir_credenciais_igdb", { credenciais }, undefined);
/** Busca de novo os metadados de um jogo. */
export const buscarMetadados = (id: string) => chamar("buscar_metadados", { id }, undefined);
/** Metadados dos jogos que ainda não foram buscados; devolve quantos foram preenchidos. */
export const completarMetadados = () => chamar("completar_metadados", undefined, 0);

/** Jogo aberto pelo Yurin que ainda está rodando. `desde` em segundos desde 1970. */
export type SessaoAtual = { id: string; titulo: string; desde: number };
const sessaoDeExemplo = (): SessaoAtual | null =>
  comExemplo ? { id: "exemplo:0", titulo: "Aurora Drift", desde: Math.floor(Date.now() / 1000) - 47 * 60 } : null;
export const sessaoAtual = () =>
  temNucleo ? invoke<SessaoAtual | null>("sessao_atual") : Promise.resolve(sessaoDeExemplo());
export const fecharJogo = () => chamar("fechar_jogo", undefined, undefined);
export const abrirMenuRapido = () => chamar("abrir_menu_rapido", undefined, undefined);
export const fecharMenuRapido = () => chamar("fechar_menu_rapido", undefined, undefined);
export const irParaYurin = () => chamar("ir_para_yurin", undefined, undefined);

// Aba Web (Brave). No navegador, `?exemplo` finge um Brave instalado.
export const caminhoBrave = () =>
  chamar<string | null>("caminho_brave", undefined, comExemplo ? String.raw`C:\Program Files\BraveSoftware\Brave-Browser\Application\brave.exe` : null);
export const definirBrave = (caminho: string) => chamar("definir_brave", { caminho }, undefined);
export const abrirBrave = (texto?: string) => chamar("abrir_brave", { texto: texto ?? null }, undefined);
export const normalizarEndereco = (texto: string) =>
  chamar("normalizar_endereco", { texto }, /^https?:\/\//.test(texto.trim()) ? texto.trim() : `https://${texto.trim()}`);

// ---------- Configurações do sistema ----------
// No navegador, `?exemplo` mostra dados de exemplo; sem ele, as telas aparecem vazias.
export type PaginaWindows =
  | "inicio" | "bluetooth" | "rede" | "wifi" | "som" | "tela" | "energia" | "atualizacoes" | "dataHora" | "contas" | "apps";
export const abrirConfiguracaoWindows = (paginaId: PaginaWindows) =>
  chamar("abrir_configuracao_windows", { paginaId }, undefined);

export type SaidaAudio = { id: string; nome: string; padrao: boolean };
export type EstadoAudio = { volume: number | null; mudo: boolean; saidas: SaidaAudio[] };
export const estadoAudio = () =>
  chamar<EstadoAudio>("estado_audio", undefined, comExemplo
    ? { volume: 40, mudo: false, saidas: [{ id: "a", nome: "TV (HDMI)", padrao: true }, { id: "b", nome: "Fone USB", padrao: false }] }
    : { volume: null, mudo: false, saidas: [] });
export const definirVolume = (volume: number) => chamar("definir_volume", { volume }, undefined);
export const definirMudo = (mudo: boolean) => chamar("definir_mudo", { mudo }, undefined);
export const definirSaida = (id: string) => chamar("definir_saida", { id }, undefined);

/** Mídia em reprodução no Windows (a mesma do painel de volume); `null` quando nada toca. */
export type Midia = { titulo: string; artista: string; tocando: boolean };
export const midiaAtual = () =>
  chamar<Midia | null>("midia_atual", undefined, comExemplo ? { titulo: "Maré Lenta", artista: "Trilha de exemplo", tocando: true } : null);
export type AcaoMidia = "alternar" | "proxima" | "anterior";
export const controlarMidia = (acao: AcaoMidia) => chamar("controlar_midia", { acao }, undefined);

export type RedeWifi = { ssid: string; sinal: number; protegida: boolean; conectada: boolean; salva: boolean; suportada: boolean };
export type EstadoWifi = { disponivel: boolean; redes: RedeWifi[] };
export const estadoWifi = () =>
  chamar<EstadoWifi>("estado_wifi", undefined, comExemplo
    ? { disponivel: true, redes: [
        { ssid: "Casa", sinal: 92, protegida: true, conectada: true, salva: true, suportada: true },
        { ssid: "Vizinho 5G", sinal: 48, protegida: true, conectada: false, salva: false, suportada: true },
        { ssid: "Café aberto", sinal: 30, protegida: false, conectada: false, salva: false, suportada: true },
      ] }
    : { disponivel: false, redes: [] });
export const buscarRedes = () => chamar("buscar_redes", undefined, undefined);
export const conectarWifi = (ssid: string, senha?: string) => chamar("conectar_wifi", { ssid, senha: senha ?? null }, undefined);
export const desconectarWifi = () => chamar("desconectar_wifi", undefined, undefined);

export type ModoTela = { largura: number; altura: number; hz: number };
export type Monitor = {
  id: string; nome: string; principal: boolean; atual: ModoTela; modos: ModoTela[]; hdrSuportado: boolean; hdrLigado: boolean;
};
export const monitores = () =>
  chamar<Monitor[]>("monitores", undefined, comExemplo
    ? [{ id: String.raw`\.\DISPLAY1`, nome: "TV da sala", principal: true, atual: { largura: 1920, altura: 1080, hz: 60 },
        modos: [
          { largura: 3840, altura: 2160, hz: 60 }, { largura: 1920, altura: 1080, hz: 120 },
          { largura: 1920, altura: 1080, hz: 60 }, { largura: 1280, altura: 720, hz: 60 },
        ], hdrSuportado: true, hdrLigado: false }]
    : []);
/** Aplica o modo por 15 s; devolve o token para `manterModo`. */
export const aplicarModo = (monitor: string, modo: ModoTela) => chamar<number>("aplicar_modo", { monitor, ...modo }, 1);
export const manterModo = (token: number) => chamar("manter_modo", { token }, undefined);
export const reverterModo = (token: number) => chamar("reverter_modo", { token }, undefined);
export const definirHdr = (monitor: string, ligado: boolean) => chamar("definir_hdr", { monitor, ligado }, undefined);

export type PlanoEnergia = { id: string; nome: string; ativo: boolean };
export const planosDeEnergia = () =>
  chamar<PlanoEnergia[]>("planos_de_energia", undefined, comExemplo
    ? [{ id: "1", nome: "Equilibrado", ativo: true }, { id: "2", nome: "Alto desempenho", ativo: false }]
    : []);
export const definirPlanoDeEnergia = (id: string) => chamar("definir_plano_de_energia", { id }, undefined);
export const acaoDeEnergia = (acao: "suspender" | "reiniciar" | "desligar") => chamar("energia", { acao }, undefined);

// Teclado virtual: digita na janela da frente (no navegador, não faz nada).
export type TeclaEspecial = "apagar" | "enter" | "tab" | "esquerda" | "direita";
export const abrirTeclado = () => chamar("abrir_teclado", undefined, undefined);
export const fecharTeclado = () => chamar("fechar_teclado", undefined, undefined);
export const digitar = (texto: string) => chamar("digitar", { texto }, undefined);
export const teclaEspecial = (tecla: TeclaEspecial) => chamar("tecla_especial", { tecla }, undefined);

/** Perfil de controle do app que estava na frente quando o menu rápido abriu (null: Yurin ou o jogo). */
export type PerfilJanela = { nome: string; mouseVirtual: boolean };
export const perfilDaJanela = () =>
  temNucleo
    ? invoke<PerfilJanela | null>("perfil_da_janela")
    : Promise.resolve<PerfilJanela | null>(comExemplo ? { nome: "brave", mouseVirtual: true } : null);
export const definirMouseVirtual = (ligado: boolean) => chamar("definir_mouse_virtual", { ligado }, undefined);
/** Fecha (como o X) o app externo que estava na frente quando o menu rápido abriu. */
export const fecharJanelaAnterior = () => chamar("fechar_janela_anterior", undefined, undefined);
/** Janela aberta para o seletor de janelas; `id` 0 é o Yurin. */
export type JanelaAberta = { id: number; titulo: string; app: string };
const janelasDeExemplo: JanelaAberta[] = [
  { id: 11, titulo: "Aurora Drift", app: "AuroraDrift" },
  { id: 0, titulo: "Yurin", app: "Yurin" },
  { id: 12, titulo: "Página inicial - Brave", app: "brave" },
  { id: 13, titulo: "Bluetooth e dispositivos", app: "SystemSettings" },
];
export const listarJanelas = () => chamar<JanelaAberta[]>("listar_janelas", undefined, comExemplo ? janelasDeExemplo : []);
export const alternarParaJanela = (id: number) => chamar("alternar_para_janela", { id }, undefined);
/** Perfil de controle de um app da Biblioteca, pelo executável (página do app). */
export const mouseVirtualDoExe = (caminho: string) => chamar<boolean>("mouse_virtual_do_exe", { caminho }, comExemplo);
export const definirMouseVirtualDoExe = (caminho: string, ligado: boolean) =>
  chamar("definir_mouse_virtual_do_exe", { caminho, ligado }, undefined);
export const iniciarJogoNoNucleo = (id: string) => chamar("iniciar_jogo", { id }, undefined);
export const definirFavorito = (id: string, favorito: boolean) => chamar("definir_favorito", { id, favorito }, undefined);

export type DadosJogoManual = { titulo: string; executavel: string; argumentos: string | null };
/** Com `app`, cria um app (aba Apps) em vez de um jogo. */
export const adicionarJogoManual = (dados: DadosJogoManual, app = false) =>
  chamar("adicionar_jogo_manual", { ...dados, app }, "");
export const editarJogoManual = (id: string, dados: DadosJogoManual) =>
  chamar("editar_jogo_manual", { id, ...dados }, undefined);
export const removerJogo = (id: string) => chamar("remover_jogo", { id }, undefined);

export const perfisEmulador = () => chamar<PerfilEmulador[]>("perfis_emulador", undefined, []);
export const listarEmuladores = async (): Promise<Emulador[]> => {
  if (temNucleo) return invoke<Emulador[]>("listar_emuladores");
  return comExemplo ? (await import("./exemplo")).emuladoresDeExemplo() : [];
};
export const adicionarEmulador = (dados: DadosEmulador) => chamar("adicionar_emulador", { dados }, 0);
export const editarEmulador = (id: number, dados: DadosEmulador) => chamar("editar_emulador", { id, dados }, undefined);
export const removerEmulador = (id: number) => chamar("remover_emulador", { id }, undefined);

export const buscarArtes = (id: string, tipo: TipoArte) => chamar<OpcaoArte[]>("buscar_artes", { id, tipo }, []);
export const definirArteUrl = (id: string, tipo: TipoArte, url: string) =>
  chamar("definir_arte_url", { id, tipo, url }, undefined);
export const definirArteArquivo = (id: string, tipo: TipoArte, caminho: string) =>
  chamar("definir_arte_arquivo", { id, tipo, caminho }, undefined);
export const removerArte = (id: string, tipo: TipoArte) => chamar("remover_arte", { id, tipo }, undefined);

export const steamGridDbConfigurado = () => chamar("steamgriddb_configurado", undefined, false);
export const definirChaveSteamGridDb = (chave: string | null) =>
  chamar("definir_chave_steamgriddb", { chave }, undefined);

export const screenScraperConfigurado = () => chamar("screenscraper_configurado", undefined, false);
export const definirCredenciaisScreenScraper = (credenciais: CredenciaisScreenScraper | null) =>
  chamar("definir_credenciais_screenscraper", { credenciais }, undefined);

export const lerConfig = () => chamar<Record<string, string>>("ler_config", undefined, {});
export const gravarConfig = (chave: string, valor: string) => chamar("gravar_config", { chave, valor }, undefined);

/** Vibra o controle pelo núcleo (SDL3). Intensidades de 0 a 1. */
export const vibrarControle = (forte: number, fraco: number, ms: number) =>
  chamar("vibrar_controle", { forte, fraco, ms }, undefined).catch(() => undefined);

// ---------- Arquivos ----------
export type ItemArquivo = {
  nome: string;
  caminho: string;
  pasta: boolean;
  /** Bytes (0 nas pastas). */
  tamanho: number;
  /** Segundos desde 1970 (UTC). */
  modificado: number | null;
  oculto: boolean;
};
export type TipoLocal = "areaDeTrabalho" | "documentos" | "downloads" | "imagens" | "videos" | "musicas" | "disco";
/** Pasta do usuário ou disco; `nome` é o rótulo do volume (pode ser vazio). */
export type LocalArquivo = { tipo: TipoLocal; nome: string; caminho: string; livre: number | null; total: number | null };

export const locaisArquivos = async (): Promise<LocalArquivo[]> => {
  if (temNucleo) return invoke<LocalArquivo[]>("locais_arquivos");
  return comExemplo ? (await import("./exemplo")).locaisDeExemplo() : [];
};
export const listarPasta = async (caminho: string, ocultos: boolean): Promise<ItemArquivo[]> => {
  if (temNucleo) return invoke<ItemArquivo[]>("listar_pasta", { caminho, ocultos });
  return comExemplo ? (await import("./exemplo")).pastaDeExemplo(caminho) : [];
};
export const abrirArquivo = (caminho: string) => chamar("abrir_arquivo", { caminho }, undefined);
/** Devolve o caminho da pasta criada. */
export const criarPasta = (pai: string, nome: string) => chamar("criar_pasta", { pai, nome }, "");
/** Devolve o caminho novo. */
export const renomearItem = (caminho: string, nome: string) => chamar("renomear", { caminho, nome }, "");
/** Copia (ou move) para a pasta `destino`; nomes repetidos ganham outro nome. */
export const colarItens = (origens: string[], destino: string, mover: boolean) =>
  chamar("colar", { origens, destino, mover }, undefined);
export const paraLixeira = (caminhos: string[]) => chamar("para_lixeira", { caminhos }, undefined);
/** Extrai .zip/.7z numa pasta nova ao lado; devolve a pasta. */
export const extrairArquivo = (caminho: string) => chamar("extrair", { caminho }, "");
